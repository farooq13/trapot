use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

use crate::constants::CONFIG_SEED;
use crate::error::TrapotError;
use crate::state::ProtocolConfig;

/// IX-01. Accounts, as in the instruction card.
///
/// Not yet included (added in Sprint 2 together with their tests):
/// `program` and `program_data`, used to prove the signer is the deployer
/// (REQ-43).
#[derive(Accounts)]
pub struct InitializeProtocol<'info> {
    /// Pays the rent for `config` and becomes the protocol admin.
    #[account(mut)]
    pub admin: Signer<'info>,

    /// The settings account. `init` makes a second initialization fail in the
    /// System program (REQ-02): the account already exists.
    #[account(
        init,
        payer = admin,
        space = 8 + ProtocolConfig::INIT_SPACE,
        seeds = [CONFIG_SEED],
        bump,
    )]
    pub config: Account<'info, ProtocolConfig>,

    /// The quote token (USDC). Typed as a legacy SPL mint: Token-2022 tokens
    /// are out of scope for the proof of concept.
    pub quote_mint: Account<'info, Mint>,

    /// CHECK: only its address is stored. Whether it is an executable program
    /// is verified in Sprint 2 (REQ-44).
    pub swap_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(_ctx: Context<InitializeProtocol>, _funds_ceiling: u64) -> Result<()> {
    // TRP-013 (Sprint 2): record admin, quote_mint, swap_program, funds_ceiling,
    // total_funded = 0 and the bump.
    err!(TrapotError::NotImplemented)
}
