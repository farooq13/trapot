# Trapot — GitHub Project plan (condensed)

This is the working copy kept in the repo. The full plan — every backlog
item, the complete 8-sprint roadmap, example issue cards and the GitHub
Project view/field configuration — lives in the project's shared doc; ask
the Product Owner for the link if you don't have it. This file has what you
need day to day.

## Cadence

One-week sprints, Monday to Sunday. Planning Monday, refinement Thursday,
review and retro Sunday. Story points: Fibonacci (1, 2, 3, 5, 8); split
anything larger. At most two "In progress" items per person.

## Priority

P0 Critical (blocks the sprint goal, or risks funds/keys) · P1 High (needed
for the current milestone) · P2 Medium (valuable, not on the critical path)
· P3 Low (future feature, in the icebox).

## Definition of Ready

Actor, goal and benefit; acceptance criteria as Given/When/Then; the UC/REQ/IX
IDs it traces to; 8 points or less; no unresolved dependency; Priority and
Area set.

## Definition of Done

| Area | Done means |
| --- | --- |
| All work | Acceptance criteria met, PR reviewed and merged, CI green, docs updated, demonstrable |
| On-chain | `req_XX_...` tests pass and failed before the code existed; clippy clean; checked arithmetic; every account validated; error names match `docs/spec/requirements.md` |
| Frontend | Loading/empty/error states; keyboard and screen-reader basics; responsive at 360/768/1280px; no `any` |
| Backend | OpenAPI updated; input validated with Zod; unit + integration tests; structured logs with no secrets |
| Agent | Idempotent execution; a dry-run mode; the kill switch tested |

## Git and pull requests

Trunk-based, short-lived branches (`feat/TRP-017-buy-instruction`),
Conventional Commits, squash merges. Every PR closes an issue and lists the
REQ IDs it covers. Two approvals for `programs/`/`tests/`, one elsewhere.
On-chain work is tests-first: write the REQ test, watch it fail, then write
the code (see `tests/tests/` for the Sprint 1 example).

## Milestones

| Milestone | Window | Goal |
| --- | --- | --- |
| M0 Foundation | Dec 7–13, 2026 | Spec locked; repo, CI, test harness ready |
| M1 Proof of concept | Dec 14–27, 2026 | Create/fund/trade/halt/pause/withdraw work end to end against a mock swap |
| M2 Devnet alpha | Dec 28, 2026 – Jan 31, 2027 | Real swaps via Jupiter; the agent runs; full app; alerts |
| M3 Private beta | Feb–Mar 2027 | Test funds with invited traders; audit prep |
| M4 Audited launch | Q2 2027 | Capped mainnet after an external audit |
| M5 Expansion | H2 2027 | Keepers, approve-to-execute, perps |

## Sprint 1 (current, Dec 7–13, 2026) — status

Goal: the specification is locked, and the repo/CI/test harness are ready.

- [x] TRP-001/002/003 — LOI, program specification, self-check and red team
- [x] TRP-010 — Anchor workspace + LiteSVM harness
- [x] TRP-012 — Failing (red) tests for REQ-01 to REQ-10
- [x] TRP-004 — Monorepo, labels, issue templates, CODEOWNERS
- [x] TRP-005 — CI for Rust (program.yml) and TypeScript (web.yml, api.yml) + security.yml

Sprint 2 implements IX-01 to IX-03 against these tests, then IX-04 to IX-07
in Sprint 3 for the Sprint 3 demo. See `docs/spec/requirements.md` and
`docs/spec/architecture.md` for what each instruction must do.
