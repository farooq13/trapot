//! One module per instruction. Each module holds the account list
//! (`#[derive(Accounts)]`) and a `handler` function.

pub mod create_agent;
pub mod fund_agent;
pub mod initialize_protocol;

// Anchor needs the generated client-account modules re-exported at the crate
// root. Every module has a function called `handler`, so the glob re-exports
// overlap; that is harmless because `lib.rs` always calls handlers through
// their module path (for example `instructions::fund_agent::handler`).
#[allow(ambiguous_glob_reexports)]
pub use create_agent::*;
#[allow(ambiguous_glob_reexports)]
pub use fund_agent::*;
#[allow(ambiguous_glob_reexports)]
pub use initialize_protocol::*;
