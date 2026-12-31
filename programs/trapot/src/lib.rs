//! # Trapot
//!
//! A non-custodial, rule-bound trading agent for Solana tokens. A trader gives
//! an agent a limited USDC budget and a mandate. The program lets the agent
//! trade only inside that mandate and halts it automatically once its net
//! realized loss reaches the mandate's limit.
//!
//! Behaviour is defined by the specification in `docs/spec`: use cases (UC),
//! requirements (REQ) and instruction cards (IX). Every instruction below
//! names the requirements it implements.
//!
//! ## Status
//! All seven instructions (IX-01 to IX-07) are implemented. 43 of the 50
//! requirement tests in `tests/` pass; REQ-37 to REQ-40, the four
//! program-wide invariants, are the one known gap, pending a fuzzing-tool
//! choice (see the ADRs).

use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

pub use instructions::*;
pub use instructions::pause_agent::__client_accounts_pause_agent;
pub use instructions::withdraw_usdc::__client_accounts_withdraw_usdc;
use state::Mandate;

// Placeholder ID for local development. `anchor keys sync` replaces it with
// the real deploy key. Never reuse a development key on mainnet.
declare_id!("XeeNSj4se58uuhrULxMk2uXRpv3B1zNiwGhvKhLk2c9");

#[program]
pub mod trapot {
    use super::*;

    /// IX-01 (UC-01): record the protocol settings once.
    /// Implements REQ-01, REQ-02, REQ-43, REQ-44.
    pub fn initialize_protocol(ctx: Context<InitializeProtocol>, funds_ceiling: u64) -> Result<()> {
        instructions::initialize_protocol::handler(ctx, funds_ceiling)
    }

    /// IX-02 (UC-02): create an agent with a mandate.
    /// Implements REQ-03 to REQ-05, REQ-42, REQ-45.
    pub fn create_agent(ctx: Context<CreateAgent>, agent_id: u64, mandate: Mandate) -> Result<()> {
        instructions::create_agent::handler(ctx, agent_id, mandate)
    }

    /// IX-03 (UC-03): move USDC from the trader into the agent's budget.
    /// Implements REQ-06 to REQ-10.
    pub fn fund_agent(ctx: Context<FundAgent>, amount: u64) -> Result<()> {
        instructions::fund_agent::handler(ctx, amount)
    }

    /// IX-04 (UC-05): the agent buys a token within its mandate.
    /// Implements REQ-11 to REQ-21, REQ-46 to REQ-50.
    pub fn buy<'info>(
        ctx: Context<'info, Buy<'info>>,
        amount_in: u64,
        min_amount_out: u64,
        swap_data: Vec<u8>,
    ) -> Result<()> {
        instructions::buy::handler(ctx, amount_in, min_amount_out, swap_data)
    }

    /// IX-05 (UC-05, UC-07): the agent wallet or the trader sells, possibly
    /// triggering the automatic halt.
    /// Implements REQ-15 to REQ-17, REQ-20, REQ-21, REQ-22 to REQ-28, REQ-48, REQ-50.
    pub fn sell<'info>(
        ctx: Context<'info, Sell<'info>>,
        tokens_in: u64,
        min_usdc_out: u64,
        swap_data: Vec<u8>,
    ) -> Result<()> {
        instructions::sell::handler(ctx, tokens_in, min_usdc_out, swap_data)
    }

    /// IX-06 (UC-09): the trader or the guardian pauses the agent.
    /// Implements REQ-29 to REQ-32.
    pub fn pause_agent(ctx: Context<PauseAgent>) -> Result<()> {
        instructions::pause_agent::handler(ctx)
    }

    /// IX-07 (UC-10): the trader withdraws USDC once the agent is not Active.
    /// Implements REQ-33 to REQ-36, REQ-41.
    pub fn withdraw_usdc(ctx: Context<WithdrawUsdc>, amount: u64) -> Result<()> {
        instructions::withdraw_usdc::handler(ctx, amount)
    }
}
