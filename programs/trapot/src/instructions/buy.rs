use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::constants::{AGENT_SEED, POSITION_SEED};
use crate::error::TrapotError;
use crate::instructions::swap::{
    invoke_swap_route, require_foreign_balances_unchanged, snapshot_foreign_balances,
};
use crate::state::{Agent, AgentStatus, Position, ProtocolConfig};

/// IX-04. Accounts, as in the instruction card.
#[derive(Accounts)]
pub struct Buy<'info> {
    /// The wallet named in the agent's mandate. Pays rent for a token's
    /// first-ever trade (a new vault and position).
    #[account(mut)]
    pub agent_wallet: Signer<'info>,

    pub config: Account<'info, ProtocolConfig>,

    #[account(mut)]
    pub agent: Account<'info, Agent>,

    #[account(mut, token::mint = config.quote_mint, token::authority = agent)]
    pub usdc_vault: Account<'info, TokenAccount>,

    /// REQ-47: the quote token itself can never be the traded token.
    #[account(constraint = token_mint.key() != config.quote_mint @ TrapotError::CannotBuyQuoteToken)]
    pub token_mint: Account<'info, Mint>,

    /// Created the first time this agent trades this token; reused after.
    #[account(
        init_if_needed,
        payer = agent_wallet,
        associated_token::mint = token_mint,
        associated_token::authority = agent,
    )]
    pub token_vault: Account<'info, TokenAccount>,

    /// Created the first time this agent trades this token; reused after.
    #[account(
        init_if_needed,
        payer = agent_wallet,
        space = 8 + Position::INIT_SPACE,
        seeds = [POSITION_SEED, agent.key().as_ref(), token_mint.key().as_ref()],
        bump,
    )]
    pub position: Account<'info, Position>,

    /// CHECK: compared to `config.swap_program` in the handler (REQ-17).
    pub swap_program: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    // `remaining_accounts` (not a named field): the swap route's own
    // accounts, forwarded to `swap_program` unchanged. Built off-chain to
    // match whatever `swap_data` encodes.
}

pub fn handler<'info>(
    ctx: Context<'info, Buy<'info>>,
    amount_in: u64,
    min_amount_out: u64,
    swap_data: Vec<u8>,
) -> Result<()> {
    let agent = &ctx.accounts.agent;

    // REQ-13: only the agent wallet may buy.
    require_keys_eq!(
        agent.mandate.agent_wallet,
        ctx.accounts.agent_wallet.key(),
        TrapotError::NotAgentWallet
    );
    // REQ-15, REQ-16: the agent wallet may trade only while Active and
    // unexpired. (A sale by the trader, in `sell`, is exempt — REQ-25.)
    require!(
        agent.status == AgentStatus::Active,
        TrapotError::AgentNotActive
    );
    require!(
        agent.mandate.expires_at > Clock::get()?.unix_timestamp,
        TrapotError::AgentExpired
    );
    // REQ-17 (part 1): only the protocol's one allowed swap program.
    require_keys_eq!(
        *ctx.accounts.swap_program.key,
        config_swap_program(&ctx),
        TrapotError::SwapProgramNotAllowed
    );
    // REQ-48: no zero-amount trades.
    require!(amount_in > 0, TrapotError::ZeroAmount);
    // REQ-14: the mandate's per-trade cap.
    require!(
        amount_in <= agent.mandate.max_trade,
        TrapotError::TradeTooLarge
    );
    // REQ-46: cannot spend more than the agent actually holds.
    require!(
        amount_in <= ctx.accounts.usdc_vault.amount,
        TrapotError::InsufficientUsdc
    );
    // REQ-18, REQ-19: the token's authorities must match the mandate's
    // criteria, exactly as the chain can show them.
    if agent.mandate.require_no_mint_authority {
        require!(
            ctx.accounts.token_mint.mint_authority.is_none(),
            TrapotError::MintAuthorityNotRevoked
        );
    }
    if agent.mandate.require_no_freeze_authority {
        require!(
            ctx.accounts.token_mint.freeze_authority.is_none(),
            TrapotError::FreezeAuthorityNotRevoked
        );
    }

    let before_usdc = ctx.accounts.usdc_vault.amount;
    let before_token = ctx.accounts.token_vault.amount;
    let known_accounts = [
        ctx.accounts.usdc_vault.key(),
        ctx.accounts.token_vault.key(),
    ];
    let foreign_before = snapshot_foreign_balances(
        ctx.remaining_accounts,
        &ctx.accounts.agent.key(),
        &known_accounts,
    );

    let agent_key = ctx.accounts.agent.key();
    let trader = ctx.accounts.agent.trader;
    let agent_id_bytes = ctx.accounts.agent.agent_id.to_le_bytes();
    let agent_bump = [ctx.accounts.agent.bump];
    let agent_signer_seeds: &[&[u8]] = &[AGENT_SEED, trader.as_ref(), &agent_id_bytes, &agent_bump];

    invoke_swap_route(
        &ctx.accounts.swap_program,
        ctx.remaining_accounts,
        &swap_data,
        &agent_key,
        agent_signer_seeds,
    )?;

    ctx.accounts.usdc_vault.reload()?;
    ctx.accounts.token_vault.reload()?;
    require_foreign_balances_unchanged(ctx.remaining_accounts, &foreign_before)?;

    // REQ-20: the swap must not have spent more USDC than stated.
    let after_usdc = ctx.accounts.usdc_vault.amount;
    let actual_spent = before_usdc
        .checked_sub(after_usdc)
        .ok_or(TrapotError::SwapSpentTooMuch)?;
    require!(actual_spent <= amount_in, TrapotError::SwapSpentTooMuch);

    // REQ-49, REQ-21: the swap must have delivered something, and at least
    // the stated minimum.
    let after_token = ctx.accounts.token_vault.amount;
    let received = after_token.saturating_sub(before_token);
    require!(received > 0, TrapotError::NothingDelivered);
    require!(received >= min_amount_out, TrapotError::SlippageExceeded);

    // REQ-11, REQ-12: record the buy.
    let position = &mut ctx.accounts.position;
    let is_new_position = position.agent == Pubkey::default();
    if is_new_position {
        position.agent = agent_key;
        position.mint = ctx.accounts.token_mint.key();
        position.bump = ctx.bumps.position;
    }
    position.token_amount = position
        .token_amount
        .checked_add(received)
        .ok_or(TrapotError::MathOverflow)?;
    position.cost_basis = position
        .cost_basis
        .checked_add(actual_spent)
        .ok_or(TrapotError::MathOverflow)?;

    Ok(())
}

/// Reads `config.swap_program` through an immutable borrow scoped to just
/// this call, so the rest of the handler can still borrow `ctx` mutably.
fn config_swap_program(ctx: &Context<Buy>) -> Pubkey {
    ctx.accounts.config.swap_program
}