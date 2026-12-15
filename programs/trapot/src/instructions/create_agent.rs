use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::constants::{AGENT_SEED, CONFIG_SEED};
use crate::error::TrapotError;
use crate::state::{Agent, Mandate, ProtocolConfig};

/// IX-02. Accounts, as in the instruction card.
#[derive(Accounts)]
#[instruction(agent_id: u64)]
pub struct CreateAgent<'info> {
    /// The trader. Pays the rent and owns the agent and its funds.
    #[account(mut)]
    pub trader: Signer<'info>,

    /// Read-only: only the quote mint is needed. Reusing the stored bump
    /// (`bump = config.bump`) avoids an expensive address search.
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, ProtocolConfig>,

    /// The agent. `init` makes a repeated agent ID fail in the System program
    /// (REQ-45): the account already exists.
    #[account(
        init,
        payer = trader,
        space = 8 + Agent::INIT_SPACE,
        seeds = [AGENT_SEED, trader.key().as_ref(), &agent_id.to_le_bytes()],
        bump,
    )]
    pub agent: Account<'info, Agent>,

    /// Must be the protocol's quote token, so no agent can hold another asset
    /// as its budget.
    #[account(address = config.quote_mint)]
    pub quote_mint: Account<'info, Mint>,

    /// The agent's USDC balance: the associated token account of the agent
    /// PDA. Because the PDA owns it, only this program can move the funds.
    #[account(
        init,
        payer = trader,
        associated_token::mint = quote_mint,
        associated_token::authority = agent,
    )]
    pub usdc_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(_ctx: Context<CreateAgent>, _agent_id: u64, _mandate: Mandate) -> Result<()> {
    // TRP-014 (Sprint 2): validate max_loss > 0 (REQ-04) and expiry in the
    // future (REQ-05), store the mandate (REQ-03), set status Active (REQ-42).
    err!(TrapotError::NotImplemented)
}
