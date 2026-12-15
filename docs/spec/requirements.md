# Trapot — Requirements (REQ-01 to REQ-50)

Each requirement traces to a use case in `use-cases.md` or is a program-wide
rule, and is implemented by one or more instructions in `architecture.md`.
Requirement tests live in `tests/tests/` and are named `req_XX_...`.

**Status (Sprint 1):** REQ-01 to REQ-10 have failing tests written
(`tests/tests/req_01_10_protocol_and_agent_setup.rs`); their instructions
(IX-01 to IX-03) are tests-first stubs, implemented in Sprint 2. REQ-11 to
REQ-50 are specified below and get their tests and implementations in
Sprint 2–3 (see the GitHub Project backlog).

## Definitions

- **Protocol settings:** admin, USDC mint, allowed swap program, funds ceiling.
- **Mandate:** agent wallet, optional guardian, maximum trade size, maximum
  loss, expiry, token criteria (mint/freeze authority revoked).
- **Position:** tokens of one mint an agent holds, with a cost basis (USDC
  spent buying them still held). A sale uses average cost.
- **Net realized result:** sum over all sales of (USDC received − cost basis
  of tokens sold). A net realized loss is negative.
- **Status:** Active, Paused or Halted — no path back to Active (REQ-39).
- **Authorized seller:** the agent wallet or the trader. **Authorized
  pauser:** the trader or the guardian.

## IX-01 initialize_protocol (UC-01)

- REQ-01 Behaviour — initializing records the protocol settings (admin,
  quote_mint, swap_program, funds_ceiling, total_funded = 0).
- REQ-02 Refusal — refuses to initialize twice.
- REQ-43 Access — only the wallet that deployed the program may initialize.
- REQ-44 Refusal — refuses an allowed swap program address that is not a
  deployed program.

## IX-02 create_agent (UC-02)

- REQ-03 Behaviour — stores the trader's mandate on a new agent.
- REQ-04 Refusal — refuses a maximum loss of zero.
- REQ-05 Refusal — refuses an expiry that is not in the future.
- REQ-42 Behaviour — a newly created agent's status is Active.
- REQ-45 Refusal — refuses a repeated agent ID for the same trader.

## IX-03 fund_agent (UC-03)

- REQ-06 Behaviour — funding moves USDC from the trader into the agent's balance.
- REQ-07 Behaviour — funding raises the protocol's total funded.
- REQ-08 Access — only the agent's own trader may fund it.
- REQ-09 Refusal — refuses to fund a non-Active agent.
- REQ-10 Refusal — refuses funding that would exceed the funds ceiling.

## IX-04 buy (UC-05)

- REQ-11 Behaviour — a buy within the mandate swaps USDC into the token
  through the allowed swap program.
- REQ-12 Behaviour — a completed buy adds the USDC spent to the position's
  cost basis.
- REQ-13 Access — only the agent wallet may buy.
- REQ-14 Refusal — refuses a buy exceeding the maximum trade size.
- REQ-15 Refusal — refuses any trade by the agent wallet when not Active.
- REQ-16 Refusal — refuses any trade by the agent wallet once expired.
- REQ-17 Refusal — refuses a trade routed through any program but the
  allowed swap program.
- REQ-18 Refusal — refuses a buy when the mandate requires a revoked mint
  authority and the token's is not revoked.
- REQ-19 Refusal — same, for the freeze authority.
- REQ-20 Refusal — refuses a swap that spends more than the stated amount.
- REQ-21 Refusal — refuses a swap that returns less than the stated minimum.
- REQ-46 Refusal — refuses a buy exceeding the agent's USDC balance.
- REQ-47 Refusal — refuses buying the quote token (USDC) itself.
- REQ-48 Refusal — refuses a trade whose amount is zero.
- REQ-49 Refusal — refuses a buy that delivers no tokens.
- REQ-50 Refusal — refuses a trade whose swap moves any asset other than
  the traded pair.

## IX-05 sell (UC-05, UC-07)

Shares REQ-15 to REQ-17, REQ-20, REQ-21, REQ-48 and REQ-50 with IX-04 (each
tested with both a buy and a sale).

- REQ-22 Behaviour — a sale swaps the stated tokens into USDC through the
  allowed swap program.
- REQ-23 Behaviour — a completed sale adds its result (USDC received minus
  the cost basis of the tokens sold) to the agent's net realized result.
- REQ-24 Access — only an authorized seller may sell.
- REQ-25 Behaviour — the trader may sell even while the agent is not Active
  (this is how a trader exits a halted or paused agent).
- REQ-26 Refusal — refuses a sale exceeding the tokens held in the position.
- REQ-27 Behaviour — a sale that brings the net realized loss to the
  maximum loss sets the agent to Halted, as part of that sale.
- REQ-28 Behaviour — a sale that leaves the loss below the maximum loss
  leaves the agent's status unchanged.

## IX-06 pause_agent (UC-09)

- REQ-29 Behaviour — the trader pausing an Active agent sets it to Paused.
- REQ-30 Behaviour — the guardian pausing an Active agent sets it to Paused.
- REQ-31 Access — only an authorized pauser may pause the agent.
- REQ-32 Refusal — refuses to pause a non-Active agent.

## IX-07 withdraw_usdc (UC-10)

- REQ-33 Behaviour — a withdrawal moves the stated USDC to the trader.
- REQ-34 Behaviour — a withdrawal reduces the protocol's total funded by the
  amount.
- REQ-41 Behaviour — a withdrawal exceeding the total funded sets it to zero
  (never below).
- REQ-35 Access — only the agent's own trader may withdraw.
- REQ-36 Refusal — refuses any withdrawal while the agent is Active (pause
  or halt first).

## Program-wide rules (fuzz-tested)

- REQ-37 — USDC/tokens never leave an agent's balance except to the trader,
  or (via the allowed swap program) back into the same agent's balance.
- REQ-38 — a single buy never spends more USDC than the agent's maximum
  trade size.
- REQ-39 — a Paused or Halted agent never returns to Active.
- REQ-40 — an agent's USDC balance plus the cost basis of its open positions
  never differs from (funded − withdrawn + net realized result), for
  anything done through the program (a direct external transfer into the
  balance is outside what the program can refuse, and is excluded from the
  fuzz check).
