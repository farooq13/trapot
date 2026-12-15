use anchor_lang::prelude::*;

/// Protocol-wide settings. One account per deployment: PDA `["config"]`.
///
/// Created by IX-01. `total_funded` is changed by IX-03 and IX-07.
#[account]
#[derive(InitSpace)]
pub struct ProtocolConfig {
    /// The wallet that initialized the protocol (a Squads multisig later).
    pub admin: Pubkey,
    /// The quote token every agent trades against (USDC).
    pub quote_mint: Pubkey,
    /// The one swap program agents may route trades through.
    pub swap_program: Pubkey,
    /// Maximum USDC the protocol will hold across all agents (beta safeguard).
    pub funds_ceiling: u64,
    /// USDC currently funded across all agents, never below zero.
    pub total_funded: u64,
    /// Cached PDA bump. Storing it avoids re-deriving the address (an
    /// expensive `find_program_address`) on every instruction.
    pub bump: u8,
}
