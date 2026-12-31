//! One module per instruction. Each module holds the account list
//! (`#[derive(Accounts)]`) and a `handler` function. `swap` is shared
//! plumbing used by `buy` and `sell`, not an instruction of its own.

pub mod buy;
pub mod create_agent;
pub mod fund_agent;
pub mod initialize_protocol;
pub mod pause_agent;
pub mod sell;
pub mod swap;
pub mod withdraw_usdc;

// Anchor needs the generated client-account modules re-exported at the crate
// root. Every module has a function called `handler`, so the glob re-exports
// overlap; that is harmless because `lib.rs` always calls handlers through
// their module path (for example `instructions::fund_agent::handler`).
#[allow(ambiguous_glob_reexports)]
pub use buy::*;
#[allow(ambiguous_glob_reexports)]
pub use create_agent::*;
#[allow(ambiguous_glob_reexports)]
pub use fund_agent::*;
#[allow(ambiguous_glob_reexports)]
pub use initialize_protocol::*;
#[allow(ambiguous_glob_reexports)]
pub use pause_agent::*;
#[allow(ambiguous_glob_reexports)]
pub use sell::*;
#[allow(ambiguous_glob_reexports)]
pub use withdraw_usdc::*;