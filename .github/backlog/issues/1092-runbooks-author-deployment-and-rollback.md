---
title: "docs(runbooks): author and sign off mainnet deployment and rollback runbooks"
labels: [docs, contract, tooling, intermediate]
epic: E37
wave: 10
depends_on: [1030, 1031]
---

## Summary

docs/MAINNET_READINESS.md explicitly requires reviewed deployment and rollback runbooks, which do not yet exist as standalone files under docs/runbooks/. Author docs/runbooks/deployment.md and docs/runbooks/rollback.md grounded in skn deploy, multisig upgrade, and the tested testnet rollback procedures.

## Acceptance criteria

- [ ] docs/runbooks/deployment.md provides a deterministic pre-flight, WASM upload, initialization, and verification checklist
- [ ] docs/runbooks/rollback.md provides step-by-step multisig WASM downgrade, storage sanity check, and pause-gate steps
- [ ] Both runbooks are reviewed, signed off, and linked in docs/MAINNET_READINESS.md and docs/site/src/SUMMARY.md

## Files

- `docs/runbooks/deployment.md`
- `docs/runbooks/rollback.md`
- `docs/MAINNET_READINESS.md`
