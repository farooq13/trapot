//! Seeds and limits shared across the program.
//!
//! Seeds are `&[u8]` constants so that the program, the tests and the
//! TypeScript SDK derive the same addresses from one documented place.

/// Seed of the single protocol settings account: `["config"]`.
pub const CONFIG_SEED: &[u8] = b"config";

/// Seed prefix of an agent account: `["agent", trader, agent_id (u64, LE)]`.
pub const AGENT_SEED: &[u8] = b"agent";

/// Seed prefix of a position account: `["position", agent, mint]`.
pub const POSITION_SEED: &[u8] = b"position";
