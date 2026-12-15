use anchor_lang::prelude::*;

/// The rules a trader gives an agent when creating it (see the Definitions in
/// the specification). It is set once at creation and never changed in the
/// proof of concept.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, PartialEq, Eq, InitSpace)]
pub struct Mandate {
    /// The only wallet allowed to buy for this agent.
    pub agent_wallet: Pubkey,
    /// Optional second wallet that may pause the agent.
    pub guardian: Option<Pubkey>,
    /// Largest USDC amount a single buy may spend.
    pub max_trade: u64,
    /// Net realized loss (USDC) at which the agent is halted.
    pub max_loss: u64,
    /// Unix timestamp after which the agent wallet may no longer trade.
    pub expires_at: i64,
    /// Token criterion: only buy tokens whose mint authority is revoked.
    pub require_no_mint_authority: bool,
    /// Token criterion: only buy tokens whose freeze authority is revoked.
    pub require_no_freeze_authority: bool,
}
