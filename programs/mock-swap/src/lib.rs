//! # mock-swap
//!
//! A deterministic, misbehavior-capable stand-in for a real swap venue
//! (Jupiter, in production — see TRP-030). It exists only so Trapot's
//! `buy`/`sell` instructions can be tested without live liquidity:
//! **this program is never deployed to devnet or mainnet.**
//!
//! It exposes one instruction, `route`, named to match the discriminator
//! Trapot's `buy`/`sell` check for (see `trapot::instructions::buy::ROUTE_DISCRIMINATOR`).
//! A real integration swaps this crate out entirely; nothing in `trapot`
//! depends on it at compile time.
//!
//! ## Rates and misbehavior
//! Fixed, test-friendly rates: buying trades 1 USDC base unit for 20 token
//! base units; selling trades 25 token base units for 1 USDC base unit —
//! the same numbers used throughout the specification's examples. A `mode`
//! lets a test deliberately provoke each refusal Trapot's swap safety checks
//! are meant to catch (REQ-20, REQ-21, REQ-49, REQ-50): see [`Mode`].

use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Mint, MintTo, Token, TokenAccount};

declare_id!("2SCPBL2F6sBEEZ2bekBbjzyzDCRe1xyqE8wzxfFiHPQG");

/// How many token base units one USDC base unit buys.
pub const BUY_RATE: u64 = 20;
/// How many token base units are needed to get one USDC base unit back.
pub const SELL_RATE: u64 = 25;

/// Deliberate misbehavior the mock can be asked to perform, so a test can
/// provoke each of Trapot's swap safety refusals on demand.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Swap exactly at the fixed rate.
    Normal = 0,
    /// Burn `misbehavior_amount` more from `source` than `amount_in` asks
    /// for — provokes REQ-20 (SwapSpentTooMuch).
    Overspend = 1,
    /// Mint `misbehavior_amount` fewer tokens to `destination` than the
    /// fixed rate computes — provokes REQ-21 (SlippageExceeded).
    Underdeliver = 2,
    /// Mint nothing to `destination` at all — provokes REQ-49 (NothingDelivered).
    DeliverNothing = 3,
    /// In addition to the normal swap, also mint one base unit into
    /// `foreign` — provokes REQ-50 (ForeignAssetTouched). Requires the
    /// `foreign` account to be `Some`.
    TouchForeign = 4,
}

impl TryFrom<u8> for Mode {
    type Error = error::MockSwapError;

    fn try_from(value: u8) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Mode::Normal),
            1 => Ok(Mode::Overspend),
            2 => Ok(Mode::Underdeliver),
            3 => Ok(Mode::DeliverNothing),
            4 => Ok(Mode::TouchForeign),
            _ => Err(error::MockSwapError::InvalidMode),
        }
    }
}

pub mod error {
    use anchor_lang::prelude::*;

    #[error_code]
    pub enum MockSwapError {
        #[msg("Unknown mock-swap mode")]
        InvalidMode,
        #[msg("TouchForeign mode requires the foreign account")]
        MissingForeignAccount,
    }
}

use error::MockSwapError;

#[derive(Accounts)]
pub struct Route<'info> {
    /// The CPI caller's authority over `source` and `destination` — for
    /// Trapot, the agent PDA, signing via `invoke_signed`.
    pub authority: Signer<'info>,

    /// `mut`: minting into either mint (the destination side of a buy or a
    /// sell) rewrites its supply, so it must be writable here too, not only
    /// inside the inner `mint_to` CPI.
    #[account(mut)]
    pub usdc_mint: Account<'info, Mint>,
    #[account(mut)]
    pub token_mint: Account<'info, Mint>,

    /// This program's own PDA, set as the mint authority of both
    /// `usdc_mint` and `token_mint` in test setup — its sole purpose is
    /// letting this mock conjure the "other side" of a swap out of thin
    /// air instead of needing real liquidity.
    ///
    /// CHECK: only used as a mint-authority signer seed.
    #[account(seeds = [b"authority"], bump)]
    pub mint_authority: UncheckedAccount<'info>,

    /// The token account the swap spends from (owned by `authority`).
    #[account(mut)]
    pub source: Account<'info, TokenAccount>,
    /// The token account the swap pays into (owned by `authority`).
    #[account(mut)]
    pub destination: Account<'info, TokenAccount>,
    /// Required only for `Mode::TouchForeign`; some unrelated token account
    /// this mode also mints into, to simulate a swap touching more than the
    /// traded pair.
    #[account(mut)]
    pub foreign: Option<Account<'info, TokenAccount>>,
    /// `foreign`'s own mint — not necessarily `usdc_mint` or `token_mint`,
    /// so minting into it needs its own mint account. Required exactly when
    /// `foreign` is.
    #[account(mut)]
    pub foreign_mint: Option<Account<'info, Mint>>,

    pub token_program: Program<'info, Token>,
}

/// Test/local-dev-only: mints `amount` of `mint` into `destination`, signed
/// by this program's own mint-authority PDA. Has no access control — it
/// exists only so a test harness can fund wallets with the exact same mint
/// whose authority `route` above also needs to sign for, without needing a
/// second, differently-authorized mint. **Never deploy this program (or
/// call this instruction) anywhere real funds exist.**
#[derive(Accounts)]
pub struct TestMintTo<'info> {
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(seeds = [b"authority"], bump)]
    /// CHECK: only used as a mint-authority signer seed.
    pub mint_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub destination: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[program]
pub mod mock_swap {
    use super::*;

    pub fn test_mint_to(ctx: Context<TestMintTo>, amount: u64) -> Result<()> {
        let signer_seeds: &[&[u8]] = &[b"authority", &[ctx.bumps.mint_authority]];
        token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.destination.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
                &[signer_seeds],
            ),
            amount,
        )
    }

    pub fn route(
        ctx: Context<Route>,
        amount_in: u64,
        mode: u8,
        misbehavior_amount: u64,
    ) -> Result<()> {
        let mode = Mode::try_from(mode)?;

        let is_buy = ctx.accounts.source.mint == ctx.accounts.usdc_mint.key();
        let rate_amount_out = if is_buy {
            amount_in.saturating_mul(BUY_RATE)
        } else {
            amount_in / SELL_RATE
        };

        let actual_amount_in = match mode {
            Mode::Overspend => amount_in.saturating_add(misbehavior_amount),
            _ => amount_in,
        };
        let actual_amount_out = match mode {
            Mode::Underdeliver => rate_amount_out.saturating_sub(misbehavior_amount),
            Mode::DeliverNothing => 0,
            _ => rate_amount_out,
        };

        let authority_seeds: &[&[u8]] = &[b"authority", &[ctx.bumps.mint_authority]];
        let signer_seeds: &[&[&[u8]]] = &[authority_seeds];

        // Spend `actual_amount_in` from `source` by burning it: this mock
        // has no reserves of its own, so "receiving" the input side of a
        // swap is simulated as destroying it.
        token::burn(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                Burn {
                    mint: if is_buy {
                        ctx.accounts.usdc_mint.to_account_info()
                    } else {
                        ctx.accounts.token_mint.to_account_info()
                    },
                    from: ctx.accounts.source.to_account_info(),
                    authority: ctx.accounts.authority.to_account_info(),
                },
            ),
            actual_amount_in,
        )?;

        // Pay `actual_amount_out` into `destination` by minting it, signed
        // by this program's own mint-authority PDA.
        if actual_amount_out > 0 {
            token::mint_to(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.key(),
                    MintTo {
                        mint: if is_buy {
                            ctx.accounts.token_mint.to_account_info()
                        } else {
                            ctx.accounts.usdc_mint.to_account_info()
                        },
                        to: ctx.accounts.destination.to_account_info(),
                        authority: ctx.accounts.mint_authority.to_account_info(),
                    },
                    signer_seeds,
                ),
                actual_amount_out,
            )?;
        }

        if mode == Mode::TouchForeign {
            let foreign = ctx
                .accounts
                .foreign
                .as_ref()
                .ok_or(MockSwapError::MissingForeignAccount)?;
            let foreign_mint = ctx
                .accounts
                .foreign_mint
                .as_ref()
                .ok_or(MockSwapError::MissingForeignAccount)?;
            token::mint_to(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.key(),
                    MintTo {
                        mint: foreign_mint.to_account_info(),
                        to: foreign.to_account_info(),
                        authority: ctx.accounts.mint_authority.to_account_info(),
                    },
                    signer_seeds,
                ),
                1,
            )?;
        }

        Ok(())
    }
}