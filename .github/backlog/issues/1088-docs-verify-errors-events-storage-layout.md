---
title: "docs(mainnet): verify and update ERRORS.md, EVENTS.md, and STORAGE_LAYOUT.md for v7"
labels: [docs, contract, correctness, intermediate]
epic: E37
wave: 10
depends_on: [1019]
---

## Summary

Post-audit contract updates and v7 features must be reflected accurately in ABI reference documentation. Verify and update docs/ERRORS.md, docs/EVENTS.md, docs/TREASURY_EVENTS.md, docs/GOVERNANCE_EVENTS.md, and docs/STORAGE_LAYOUT.md against the audited contract source.

## Acceptance criteria

- [ ] scripts/check-error-docs.sh passes with every #[contracterror] variant across all crates matching docs/ERRORS.md
- [ ] docs/EVENTS.md covers all v7 task, verifier, condition, staking, and dispute events emitted by contracts/keeper-registry/src/events.rs
- [ ] docs/STORAGE_LAYOUT.md reflects current Persistent/Instance keys including PendingReward and staking keys

## Files

- `docs/ERRORS.md`
- `docs/EVENTS.md`
- `docs/STORAGE_LAYOUT.md`
- `scripts/check-error-docs.sh`
