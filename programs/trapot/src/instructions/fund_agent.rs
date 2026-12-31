use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::constants::CONFIG_SEED;
use crate::error::TrapotError;
use crate::state::{Agent, AgentStatus, ProtocolConfig};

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

pub fn handler(ctx: Context<FundAgent>, amount: u64) -> Result<()> {
    // REQ-08 (the agent's own trader) is enforced by `has_one` on the
    // `agent` account in the Accounts struct, before this handler runs.

    // REQ-09: only an Active agent may be funded.
    require!(
        ctx.accounts.agent.status == AgentStatus::Active,
        TrapotError::AgentNotActive
    );

    // REQ-10: funding must not push the protocol past its funds ceiling.
    let new_total = ctx
        .accounts
        .config
        .total_funded
        .checked_add(amount)
        .ok_or(TrapotError::MathOverflow)?;
    require!(
        new_total <= ctx.accounts.config.funds_ceiling,
        TrapotError::ExceedsFundsCeiling
    );

    // REQ-06: move the USDC from the trader into the agent's balance.
    let cpi_accounts = Transfer {
        from: ctx.accounts.trader_usdc.to_account_info(),
        to: ctx.accounts.usdc_vault.to_account_info(),
        authority: ctx.accounts.trader.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.key(), cpi_accounts);
    token::transfer(cpi_ctx, amount)?;

    // REQ-07: raise the protocol's total funded by the same amount.
    ctx.accounts.config.total_funded = new_total;

    // Keep the agent's own running total in step with the protocol's (not
    // itself required by a Sprint 1 test, but REQ-40's accounting rule and
    // IX-07's withdrawal bookkeeping both depend on it being accurate).
    ctx.accounts.agent.funded = ctx
        .accounts
        .agent
        .funded
        .checked_add(amount)
        .ok_or(TrapotError::MathOverflow)?;

    Ok(())
}