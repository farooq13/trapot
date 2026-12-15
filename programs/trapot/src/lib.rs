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
//! ## Sprint 1 status
//! The state, errors and account lists for IX-01 to IX-03 exist, but their
//! handlers are tests-first stubs that return `NotImplemented`. The REQ-01 to
//! REQ-10 tests in `tests/` fail for exactly that reason until Sprint 2.

use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use instructions::*;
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
}
