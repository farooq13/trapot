# Trapot — Program specification: scope and use cases

Status: Sprint 1 proof-of-concept scope. See `requirements.md` for the REQ-xx
this implements and `architecture.md` for the accounts and instructions.

## Scope

**In scope (proof of concept).** Protocol settings set once by a single admin
wallet (UC-01); create an agent with a mandate (UC-02); fund its USDC budget
(UC-03); buy and sell Solana-based tokens — including newly launched ones —
through one allowed swap program, with an automatic halt when the net
realized loss reaches the mandate's limit (UC-05, UC-07); pause by the trader
or an optional guardian (UC-09); withdraw once the agent is not Active
(UC-10).

**Out of scope for now.** Perps, synthetic markets and leverage; keepers
(UC-06 refresh prices, UC-08 close a halted agent's positions — the trader
exits by selling instead); approve-to-execute mode (UC-04); a price oracle
(so unrealized loss and on-chain slippage limits are deferred — the funded
budget is the hard bound against a compromised agent wallet); per-token rules
beyond revoked mint/freeze authority (other criteria are checked off-chain by
the agent); Token-2022; resuming a paused/halted agent or editing a mandate;
a multisig admin with time-delayed changes (Squads); per-period budgets,
fees, keeper rewards, governance.

## Actors

| Actor | Signs | Use cases |
| --- | --- | --- |
| Admin (single wallet in the PoC) | Yes | UC-01 |
| Trader | Yes | UC-02, UC-03, UC-05 (sell, as an exit), UC-09, UC-10 |
| Agent wallet (named in the mandate; cannot withdraw) | Yes | UC-05 |
| Guardian (optional) | Yes | UC-09 |

## Use cases

| ID | Name | Actor | What changes |
| --- | --- | --- | --- |
| UC-01 | Set protocol limits | Admin | The USDC mint, the one allowed swap program and a funds ceiling are recorded once |
| UC-02 | Create an agent with a mandate | Trader | A new Active agent exists with its mandate |
| UC-03 | Fund the risk budget | Trader | USDC moves into the agent's trading balance |
| UC-05 | Place a trade | Agent (buy or sell), Trader (sell only, as an exit) | USDC and a token are swapped through the allowed swap program; the position and net realized result update |
| UC-07 | Halt the agent automatically | Whoever sells | The sale that brings the net realized loss to the maximum loss sets the agent to Halted |
| UC-09 | Pause the agent | Trader or Guardian | The agent is marked Paused |
| UC-10 | Withdraw remaining funds | Trader | USDC returns to the trader, only when the agent is not Active |

Deferred: UC-04 (approve a proposed trade), UC-06 (refresh prices), UC-08
(close a halted agent's positions).
