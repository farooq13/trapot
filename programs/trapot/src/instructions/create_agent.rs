use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::constants::{AGENT_SEED, CONFIG_SEED};
use crate::error::TrapotError;
use crate::state::{Agent, AgentStatus, Mandate, ProtocolConfig};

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

pub fn handler(ctx: Context<CreateAgent>, agent_id: u64, mandate: Mandate) -> Result<()> {
    // REQ-04: the maximum loss must be a real limit, not a no-op one.
    require!(mandate.max_loss > 0, TrapotError::InvalidMaxLoss);

    // REQ-05: the expiry must still be ahead of us.
    let now = Clock::get()?.unix_timestamp;
    require!(mandate.expires_at > now, TrapotError::ExpiryNotInFuture);

    // REQ-03, REQ-42: store the mandate and start the agent Active, with a
    // clean slate. REQ-45 (no duplicate agent ID) is enforced by `init` on
    // the `agent` account itself: a repeat fails in the System program
    // before this handler runs at all.
    let agent = &mut ctx.accounts.agent;
    agent.trader = *ctx.accounts.trader.key;
    agent.agent_id = agent_id;
    agent.mandate = mandate;
    agent.status = AgentStatus::Active;
    agent.funded = 0;
    agent.withdrawn = 0;
    agent.realized_result = 0;
    agent.bump = ctx.bumps.agent;

    Ok(())
}