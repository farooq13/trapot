use anchor_lang::prelude::*;

use super::Mandate;

/// Lifecycle of an agent. There is deliberately no way back to `Active`
/// (REQ-39): a paused or halted agent stays stopped.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq, InitSpace)]
pub enum AgentStatus {
    Active,
    Paused,
    Halted,
}

/// One trading agent. PDA `["agent", trader, agent_id (u64, little-endian)]`.
///
/// Created by IX-02. Changed by IX-03, IX-05, IX-06 and IX-07.
///
/// The agent's USDC sits in the associated token account of this PDA, so only
/// this program (signing with the PDA seeds) can move it.
#[account]
#[derive(InitSpace)]
pub struct Agent {
    /// The trader who owns the agent and the funds.
    pub trader: Pubkey,
    /// Trader-chosen identifier, part of the PDA seeds.
    pub agent_id: u64,
    pub mandate: Mandate,
    pub status: AgentStatus,
    /// Total USDC funded into the agent (base units).
    pub funded: u64,
    /// Total USDC withdrawn from the agent (base units).
    pub withdrawn: u64,
    /// Net realized result in USDC base units: the sum over all sales of
    /// `USDC received - cost basis of the tokens sold`. Negative is a loss.
    pub realized_result: i64,
    /// Cached PDA bump (see `ProtocolConfig::bump`).
    pub bump: u8,
}
