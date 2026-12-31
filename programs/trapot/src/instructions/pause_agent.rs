use anchor_lang::prelude::*;

use crate::error::TrapotError;
use crate::state::{Agent, AgentStatus};

/// IX-06. Accounts, as in the instruction card.
#[derive(Accounts)]
pub struct PauseAgent<'info> {
    /// The trader or the guardian (REQ-31).
    pub signer: Signer<'info>,

    #[account(mut)]
    pub agent: Account<'info, Agent>,
}

pub fn handler(ctx: Context<PauseAgent>) -> Result<()> {
    let agent = &mut ctx.accounts.agent;
    let signer_key = ctx.accounts.signer.key();

    // REQ-31: only the trader or the guardian may pause.
    let is_trader = signer_key == agent.trader;
    let is_guardian = agent.mandate.guardian == Some(signer_key);
    require!(is_trader || is_guardian, TrapotError::NotTraderOrGuardian);

    // REQ-32: only an Active agent can be paused.
    require!(
        agent.status == AgentStatus::Active,
        TrapotError::AgentNotActive
    );

    // REQ-29, REQ-30.
    agent.status = AgentStatus::Paused;

    Ok(())
}