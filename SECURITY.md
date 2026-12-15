# Security policy

Trapot is a proof of concept running on Solana **devnet with test funds
only**. It has not had an external security audit (see M4 in the roadmap).
Do not send real funds to any deployment before that audit is complete and
announced.

## Reporting a vulnerability

Please report security issues privately using
[GitHub's private vulnerability reporting](../../security/advisories/new)
for this repository, rather than opening a public issue. Include:

- What you found and where (file, instruction, or endpoint)
- Steps to reproduce, or a proof-of-concept transaction/request
- The impact you believe it has (e.g. funds at risk, denial of service)

We aim to acknowledge reports within 3 business days.

## Scope

In scope: the on-chain program (`programs/trapot`), the API (`apps/api`),
the agent runtime (`apps/agent`), and the web app (`apps/web`).

Out of scope: third-party infrastructure we depend on but do not control
(Solana itself, the allowed swap program, RPC providers).
