# Trapot — Architecture: accounts, instructions, traceability

Anchor program. State and seeds live in `programs/trapot/src/state/` and
`programs/trapot/src/constants.rs`; errors (one per refusal requirement) in
`programs/trapot/src/error.rs`; each instruction's accounts and handler in
`programs/trapot/src/instructions/<name>.rs`.

## Accounts

- **`ProtocolConfig`** — PDA `["config"]`. `admin`, `quote_mint`,
  `swap_program`, `funds_ceiling`, `total_funded`, `bump`.
- **`Agent`** — PDA `["agent", trader, agent_id (u64 LE)]`. `trader`,
  `agent_id`, `mandate: Mandate`, `status: AgentStatus`, `funded`,
  `withdrawn`, `realized_result: i64`, `bump`. Its USDC balance is the
  associated token account of this PDA.
- **`Position`** — PDA `["position", agent, mint]`. `agent`, `mint`,
  `token_amount`, `cost_basis`, `bump`.
- **`Mandate`** (embedded in `Agent`, not its own account) — `agent_wallet`,
  `guardian: Option<Pubkey>`, `max_trade`, `max_loss`, `expires_at`,
  `require_no_mint_authority`, `require_no_freeze_authority`.

## Instructions

| IX | Handler | Signer | Implements | CPIs |
| --- | --- | --- | --- | --- |
| IX-01 | `initialize_protocol` | Admin | REQ-01, REQ-02, REQ-43, REQ-44 | System: create_account |
| IX-02 | `create_agent` | Trader | REQ-03 to REQ-05, REQ-42, REQ-45 | Associated Token: create. System: create_account |
| IX-03 | `fund_agent` | Trader | REQ-06 to REQ-10, REQ-40 | Token: transfer (trader → agent) |
| IX-04 | `buy` | Agent | REQ-11 to REQ-21, REQ-37, REQ-38, REQ-40, REQ-46 to REQ-50 | Allowed swap program: route. Associated Token: create. System: create_account |
| IX-05 | `sell` | Agent or Trader | REQ-15 to REQ-17, REQ-20 to REQ-28, REQ-37, REQ-39, REQ-40, REQ-48, REQ-50 | Allowed swap program: route |
| IX-06 | `pause_agent` | Trader or Guardian | REQ-29 to REQ-32, REQ-39 | none |
| IX-07 | `withdraw_usdc` | Trader | REQ-33 to REQ-36, REQ-37, REQ-40, REQ-41 | Token: transfer (agent → trader) |

`buy` and `sell` check, before calling the swap program, that its instruction
data begins with the route discriminator, and afterwards that: no more than
the stated USDC was spent, no less than the stated minimum was received, some
amount was actually delivered, and no token account other than the traded
pair's changed balance (REQ-17, REQ-20, REQ-21, REQ-49, REQ-50).

## External programs

- **Token program (SPL Token)** — `transfer` (IX-03 signed by the trader,
  IX-07 signed by the agent PDA); balances read around every swap.
- **Associated Token program** — `create` (IX-02 for the USDC vault, IX-04
  for a new token vault).
- **System program** — `create_account`, via Anchor's `init`.
- **Allowed swap program** (`config.swap_program`) — the route instruction,
  built off-chain, signed by the agent PDA (IX-04, IX-05).

## Demo venue

For the Sprint 1–3 proof of concept, swaps run against a mock swap program
with fixed rates and deliberately misbehaving modes (overspend, underdeliver,
deliver nothing, touch another asset), so the refusal requirements can be
tested deterministically without live liquidity. Real devnet swaps through
Jupiter are TRP-030 (milestone M2).
