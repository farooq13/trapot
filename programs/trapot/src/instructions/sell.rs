use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::constants::AGENT_SEED;
use crate::error::TrapotError;
use crate::instructions::swap::{
    invoke_swap_route, require_foreign_balances_unchanged, snapshot_foreign_balances,
};
use crate::state::{Agent, AgentStatus, Position, ProtocolConfig};

/// IX-05. Accounts, as in the instruction card.
#[derive(Accounts)]
pub struct Sell<'info> {
    /// Either the agent wallet or the agent's own trader (REQ-24).
    pub seller: Signer<'info>,

    pub config: Account<'info, ProtocolConfig>,

    #[account(mut)]
    pub agent: Account<'info, Agent>,

    #[account(mut, token::mint = config.quote_mint, token::authority = agent)]
    pub usdc_vault: Account<'info, TokenAccount>,

    #[account(mut, token::mint = token_mint, token::authority = agent)]
    pub token_vault: Account<'info, TokenAccount>,

    pub token_mint: Account<'info, Mint>,

    #[account(mut, seeds = [crate::constants::POSITION_SEED, agent.key().as_ref(), token_mint.key().as_ref()], bump = position.bump)]
    pub position: Account<'info, Position>,

    /// CHECK: compared to `config.swap_program` in the handler (REQ-17).
    pub swap_program: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
    // `remaining_accounts` (not a named field): the swap route's own
    // accounts, forwarded to `swap_program` unchanged.
}

pub fn handler<'info>(
    ctx: Context<'info, Sell<'info>>,
    tokens_in: u64,
    min_usdc_out: u64,
    swap_data: Vec<u8>,
) -> Result<()> {
    let agent = &ctx.accounts.agent;
    let seller_key = ctx.accounts.seller.key();

    // REQ-24: only the agent wallet or the trader may sell.
    let is_agent_wallet = seller_key == agent.mandate.agent_wallet;
    let is_trader = seller_key == agent.trader;
    require!(
        is_agent_wallet || is_trader,
        TrapotError::NotAuthorizedSeller
    );

    // REQ-15, REQ-16: apply only when the agent wallet itself is selling —
    // the trader may always sell, even to exit a halted or expired agent
    // (REQ-25).
    if is_agent_wallet {
        require!(
            agent.status == AgentStatus::Active,
            TrapotError::AgentNotActive
        );
        require!(
            agent.mandate.expires_at > Clock::get()?.unix_timestamp,
            TrapotError::AgentExpired
        );
    }
    // REQ-17 (part 1): only the protocol's one allowed swap program.
    require_keys_eq!(
        *ctx.accounts.swap_program.key,
        ctx.accounts.config.swap_program,
        TrapotError::SwapProgramNotAllowed
    );
    // REQ-48: no zero-amount trades.
    require!(tokens_in > 0, TrapotError::ZeroAmount);
    // REQ-26: cannot sell more than the position holds.
    require!(
        tokens_in <= ctx.accounts.position.token_amount,
        TrapotError::SellExceedsHolding
    );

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

    // REQ-20: the swap must not have spent more of the token than stated.
    let after_token = ctx.accounts.token_vault.amount;
    let actual_spent = before_token
        .checked_sub(after_token)
        .ok_or(TrapotError::SwapSpentTooMuch)?;
    require!(actual_spent <= tokens_in, TrapotError::SwapSpentTooMuch);

    // REQ-21: the swap must have returned at least the stated minimum.
    let after_usdc = ctx.accounts.usdc_vault.amount;
    let received = after_usdc.saturating_sub(before_usdc);
    require!(received >= min_usdc_out, TrapotError::SlippageExceeded);

    // REQ-22, REQ-23: record the sale at average cost.
    let position = &mut ctx.accounts.position;
    let cost_basis_sold = (position.cost_basis as u128)
        .checked_mul(actual_spent as u128)
        .and_then(|product| product.checked_div(position.token_amount as u128))
        .and_then(|value| u64::try_from(value).ok())
        .ok_or(TrapotError::MathOverflow)?;
    position.token_amount = position
        .token_amount
        .checked_sub(actual_spent)
        .ok_or(TrapotError::MathOverflow)?;
    position.cost_basis = position
        .cost_basis
        .checked_sub(cost_basis_sold)
        .ok_or(TrapotError::MathOverflow)?;

    let result: i64 = (received as i64)
        .checked_sub(cost_basis_sold as i64)
        .ok_or(TrapotError::MathOverflow)?;
    let agent = &mut ctx.accounts.agent;
    agent.realized_result = agent
        .realized_result
        .checked_add(result)
        .ok_or(TrapotError::MathOverflow)?;

    // REQ-27, REQ-28: halt the instant the loss limit is reached, and never
    // otherwise change the status here.
    if agent.status == AgentStatus::Active {
        let max_loss: i64 = agent
            .mandate
            .max_loss
            .try_into()
            .map_err(|_| TrapotError::MathOverflow)?;
        if agent.realized_result <= -max_loss {
            agent.status = AgentStatus::Halted;
        }
    }

    Ok(())
}