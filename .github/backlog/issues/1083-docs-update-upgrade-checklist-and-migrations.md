---
title: "docs(mainnet): update UPGRADE_CHECKLIST.md and CONTRACT_MIGRATIONS.md through VERSION 7"
labels: [docs, contract, intermediate]
epic: E37
wave: 10
depends_on: [1030, 1031]
---

## Summary

docs/CONTRACT_MIGRATIONS.md currently stops at VERSION 6 even though contracts/keeper-registry/src/constants.rs ships VERSION 7 (bounded execution-dispute credits). Add the VERSION 7 migration row, update the SDK compatibility matrix for v1.0.0, and incorporate testnet upgrade/rollback lessons into docs/UPGRADE_CHECKLIST.md.

## Acceptance criteria

- [ ] docs/CONTRACT_MIGRATIONS.md documents VERSION 7 changes (MAX_PENDING_CREDITS, max_pending_credits, TooManyPendingCredits) and v1 SDK compatibility
- [ ] docs/UPGRADE_CHECKLIST.md includes Treasury, Governance, and multisig/timelock upgrade verification steps
- [ ] Storage compatibility instructions accurately match contracts/keeper-registry/src/test/ files

## Files

- `docs/CONTRACT_MIGRATIONS.md`
- `docs/UPGRADE_CHECKLIST.md`
- `contracts/keeper-registry/src/constants.rs`
