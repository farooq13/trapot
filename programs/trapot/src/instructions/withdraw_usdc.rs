use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::constants::{AGENT_SEED, CONFIG_SEED};
use crate::error::TrapotError;
use crate::state::{Agent, AgentStatus, ProtocolConfig};

/// IX-07. Accounts, as in the instruction card.
#[derive(Accounts)]
pub struct WithdrawUsdc<'info> {
    pub trader: Signer<'info>,

    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, ProtocolConfig>,

    /// `has_one` enforces REQ-35: only the agent's own trader may withdraw.
    #[account(
        mut,
        has_one = trader @ TrapotError::NotAgentTrader,
        seeds = [AGENT_SEED, agent.trader.as_ref(), &agent.agent_id.to_le_bytes()],
        bump = agent.bump,
    )]
    pub agent: Account<'info, Agent>,

    #[account(mut, token::mint = config.quote_mint, token::authority = agent)]
    pub usdc_vault: Account<'info, TokenAccount>,

    #[account(mut, token::mint = config.quote_mint, token::authority = trader)]
    pub trader_usdc: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<WithdrawUsdc>, amount: u64) -> Result<()> {
    // REQ-36: withdrawal is refused while the agent is still Active (pause
    // or let it halt first).
    require!(
        ctx.accounts.agent.status != AgentStatus::Active,
        TrapotError::AgentStillActive
    );

    // REQ-33: move the USDC to the trader. A withdrawal larger than the
    // vault's balance is refused by the Token program itself.
    let trader = ctx.accounts.agent.trader;
    let agent_id_bytes = ctx.accounts.agent.agent_id.to_le_bytes();
    let agent_bump = [ctx.accounts.agent.bump];
    let agent_signer_seeds: &[&[&[u8]]] =
        &[&[AGENT_SEED, trader.as_ref(), &agent_id_bytes, &agent_bump]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.usdc_vault.to_account_info(),
        to: ctx.accounts.trader_usdc.to_account_info(),
        authority: ctx.accounts.agent.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.key(),
        cpi_accounts,
        agent_signer_seeds,
    );
    token::transfer(cpi_ctx, amount)?;

    // REQ-34, REQ-41: lower the protocol's total funded by the same
    // amount, floored at zero rather than going negative — a withdrawal can
    // include trading gains that were never part of `total_funded`.
    ctx.accounts.config.total_funded = ctx.accounts.config.total_funded.saturating_sub(amount);
    ctx.accounts.agent.withdrawn = ctx
        .accounts
        .agent
        .withdrawn
        .checked_add(amount)
        .ok_or(TrapotError::MathOverflow)?;

    Ok(())
}