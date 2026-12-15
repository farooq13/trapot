//! Account types owned by the program.
//!
//! All accounts are small and fixed-size on purpose: there are no `Vec` or
//! `String` fields, so the space is known at compile time (`InitSpace`), no
//! reallocation is needed, and (de)serialization stays cheap in compute units.

pub mod agent;
pub mod config;
pub mod mandate;
pub mod position;

pub use agent::*;
pub use config::*;
pub use mandate::*;
pub use position::*;
