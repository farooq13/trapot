# Trapot

A non-custodial, rule-bound trading agent for Solana tokens. A trader funds
an agent with a limited USDC budget and a mandate (allowed markets, maximum
trade size, maximum loss, expiry, token criteria). The program checks the
mandate before every trade and halts the agent automatically the moment its
net realized loss reaches the limit — no keeper or trader has to catch it in
time.

Devnet proof of concept. Not audited. Test funds only. See `SECURITY.md`.

## Repository layout

```
programs/trapot/   Anchor program (Rust)
tests/              LiteSVM harness and requirement tests (req_XX_...)
apps/web/           React + TypeScript + Tailwind CSS
apps/api/           Node.js + Express + TypeScript
docs/spec/          Use cases, requirements (REQ-xx), architecture (IX-xx)
docs/plan/          Sprint cadence, Definition of Done, roadmap
docs/adr/           Architecture decision records
```

## Getting started

Requirements: Node.js 22+, pnpm, Rust (see `rust-toolchain.toml`), and
`cargo-build-sbf` for the on-chain program (`cargo install cargo-build-sbf
--locked`; see the Anchor/Agave docs for platform-tools setup).

```bash
pnpm install

# On-chain: build, then run the requirement tests against that build
anchor build   # or: cargo build-sbf --manifest-path programs/trapot/Cargo.toml
cargo test -p trapot-tests

# Web app
pnpm --filter @trapot/web dev      # http://localhost:5173

# API
cp .env.example apps/api/.env
pnpm --filter @trapot/api dev      # http://localhost:4000/health
```

## Specification-first development

Behaviour is defined before code, in three layers under `docs/spec/`:

1. **Use cases** (`use-cases.md`) — who does what, in plain words.
2. **Requirements** (`requirements.md`) — REQ-01 to REQ-50, each a single,
   testable sentence, each with a Given/When/Then test.
3. **Architecture** (`architecture.md`) — the accounts and instructions
   (IX-01 to IX-07) that implement those requirements.

Every on-chain pull request writes the requirement's test first (named
`req_XX_...`), checks that it fails, then writes code until it passes.

## Contributing

See `CONTRIBUTING.md` and `docs/plan/github-project-plan.md` for the sprint
cadence, Definition of Ready/Done, and branch/PR conventions.
