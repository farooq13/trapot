//! Named errors.
//!
//! Every refusal requirement in the specification (docs/spec/requirements.md)
//! maps to one named error here, so a test can assert the exact reason a call
//! was refused instead of just "it failed".
//!
//! Error numbers are assigned in declaration order starting at 6000. Append
//! new errors at the end (before `NotImplemented`'s removal) so numbers that
//! clients already rely on do not shift.

use anchor_lang::prelude::*;

#[error_code]
pub enum TrapotError {
    // --- IX-01 initialize_protocol -------------------------------------
    #[msg("Only the wallet that deployed the program may initialize the protocol")]
    NotDeployer, // REQ-43
    #[msg("The allowed swap program is not a deployed program")]
    SwapProgramNotExecutable, // REQ-44

    // --- IX-02 create_agent --------------------------------------------
    #[msg("The maximum loss must be greater than zero")]
    InvalidMaxLoss, // REQ-04
    #[msg("The expiry time must be in the future")]
    ExpiryNotInFuture, // REQ-05

    // --- IX-03 fund_agent / IX-07 withdraw_usdc ------------------------
    #[msg("Only the trader who created the agent may do this")]
    NotAgentTrader, // REQ-08, REQ-35
    #[msg("The agent is not Active")]
    AgentNotActive, // REQ-09, REQ-15, REQ-32
    #[msg("Funding would exceed the protocol funds ceiling")]
    ExceedsFundsCeiling, // REQ-10

    // --- IX-04 buy / IX-05 sell ----------------------------------------
    #[msg("Only the agent wallet may buy")]
    NotAgentWallet, // REQ-13
    #[msg("The buy exceeds the agent's maximum trade size")]
    TradeTooLarge, // REQ-14
    #[msg("The agent's permission has expired")]
    AgentExpired, // REQ-16
    #[msg("The trade was routed through a program that is not allowed")]
    SwapProgramNotAllowed, // REQ-17
    #[msg("The token's mint authority is not revoked")]
    MintAuthorityNotRevoked, // REQ-18
    #[msg("The token's freeze authority is not revoked")]
    FreezeAuthorityNotRevoked, // REQ-19
    #[msg("The swap spent more than the stated amount")]
    SwapSpentTooMuch, // REQ-20
    #[msg("The swap returned less than the stated minimum")]
    SlippageExceeded, // REQ-21
    #[msg("The buy exceeds the agent's USDC balance")]
    InsufficientUsdc, // REQ-46
    #[msg("The quote token (USDC) cannot be bought")]
    CannotBuyQuoteToken, // REQ-47
    #[msg("The trade amount must be greater than zero")]
    ZeroAmount, // REQ-48
    #[msg("The buy delivered no tokens")]
    NothingDelivered, // REQ-49
    #[msg("The swap moved an asset other than the traded pair")]
    ForeignAssetTouched, // REQ-50
    #[msg("Only the agent wallet or the trader may sell")]
    NotAuthorizedSeller, // REQ-24
    #[msg("The sale exceeds the tokens held in the position")]
    SellExceedsHolding, // REQ-26

    // --- IX-06 pause_agent ---------------------------------------------
    #[msg("Only the trader or the guardian may pause the agent")]
    NotTraderOrGuardian, // REQ-31

    // --- IX-07 withdraw_usdc -------------------------------------------
    #[msg("The agent is still Active: pause it before withdrawing")]
    AgentStillActive, // REQ-36

    // --- Shared ---------------------------------------------------------
    #[msg("Arithmetic overflow")]
    MathOverflow,

    /// Sprint 1 only. Every instruction body returns this until its
    /// requirement tests (written first, see tests/) are made to pass.
    /// Delete this variant when the last stub is implemented.
    #[msg("Not implemented yet (tests-first stub)")]
    NotImplemented,
}
