use anchor_lang::prelude::*;

/// What one agent holds of one token. PDA `["position", agent, mint]`.
///
/// Created by IX-04. Changed by IX-04 and IX-05.
#[account]
#[derive(InitSpace)]
pub struct Position {
    pub agent: Pubkey,
    pub mint: Pubkey,
    /// Tokens held, in the token's base units.
    pub token_amount: u64,
    /// USDC spent buying the tokens still held (base units). A sale removes
    /// `cost_basis * tokens_sold / token_amount` (average cost).
    pub cost_basis: u64,
    pub bump: u8,
}
