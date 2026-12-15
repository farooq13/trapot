//! Test harness for the Trapot program (TRP-010).
//!
//! The requirement tests (`tests/tests/*.rs`) are written *before* the code
//! they test (TRP-012). They are named after the requirement they prove, for
//! example `req_06_funding_moves_usdc_into_the_agents_balance`, so that the CI
//! traceability check (TRP-023) can match every REQ-xx in
//! `docs/spec/requirements.md` to a test.
//!
//! Layout:
//! - [`env`]    a fresh LiteSVM world with the program loaded and funded wallets
//! - [`ix`]     builders that turn plain Rust values into instructions
//! - [`assert`] helpers that check *why* a transaction was refused

pub mod assert;
pub mod env;
pub mod ix;

pub use assert::*;
pub use env::*;

// Re-exported so a test file can call `wallet.pubkey()` on a `Keypair` with
// only `use trapot_tests::*;`, instead of also importing this trait itself.
pub use solana_signer::Signer;
