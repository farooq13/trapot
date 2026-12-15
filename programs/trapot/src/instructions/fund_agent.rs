use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};

use crate::constants::CONFIG_SEED;
use crate::error::TrapotError;
use crate::state::{Agent, ProtocolConfig};

/// IX-03. Accounts, as in the instruction card.
#[derive(Accounts)]
pub struct FundAgent<'info> {
    pub trader: Signer<'info>,

    /// Mutable: `total_funded` goes up by the funded amount (REQ-07).
    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, ProtocolConfig>,

    /// `has_one` makes sure only the agent's own trader can fund it (REQ-08).
    #[account(mut, has_one = trader @ TrapotError::NotAgentTrader)]
    pub agent: Account<'info, Agent>,

    /// The trader's USDC token account (source of the funds).
    #[account(mut, token::mint = config.quote_mint, token::authority = trader)]
    pub trader_usdc: Account<'info, TokenAccount>,

    /// The agent's USDC balance (destination).
    #[account(
        mut,
        token::mint = config.quote_mint,
        token::authority = agent,
    )]
    pub usdc_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(_ctx: Context<FundAgent>, _amount: u64) -> Result<()> {
    // TRP-015 (Sprint 2): refuse when the agent is not Active (REQ-09) or the
    // ceiling would be exceeded (REQ-10), transfer the USDC (REQ-06) and raise
    // total_funded (REQ-07).
    err!(TrapotError::NotImplemented)
}
