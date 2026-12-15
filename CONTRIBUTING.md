# Contributing to Trapot

This project runs on a one-week sprint cadence described in
`docs/plan/github-project-plan.md` — read §3 ("Ways of working") before
your first pull request for the Definition of Ready / Done and branch
conventions.

## Quick start

```bash
pnpm install

# On-chain (needs cargo-build-sbf; see the Agave/Anchor docs for setup)
anchor build        # or: cargo build-sbf --manifest-path programs/trapot/Cargo.toml
cargo test -p trapot-tests

# Web
pnpm --filter @trapot/web dev

# API
pnpm --filter @trapot/api dev
```

## On-chain work is tests-first

Every requirement in `docs/spec/requirements.md` gets its test (named
`req_XX_...`) written and shown to fail _before_ the instruction it tests is
implemented. See `tests/tests/` for examples from Sprint 1.

## Pull requests

- Link the issue you're closing and the REQ/IX IDs you implemented.
- One approval for most changes; two for anything under `programs/` or `tests/`.
- A behaviour change needs the `spec-change` label and an update to the
  specification in the same pull request.
