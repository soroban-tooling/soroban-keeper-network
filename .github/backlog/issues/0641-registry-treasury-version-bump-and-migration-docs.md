---
title: "chore(contracts): bump KeeperRegistry and Treasury VERSION constants for E23"
labels: [contract, docs, good-first-issue]
epic: E23
wave: 6
depends_on: [0622, 0623, 0626, 0630]
---

## Summary

KeeperRegistry::version in contracts/keeper-registry/src/constants.rs (currently 7) and Treasury::version in contracts/treasury/src/constants.rs must reflect the new additive ABI surface (distribute_balance, unallocated_balance, propose_admin, accept_admin, matured_pending_rewards, renew_task_ttl). Bump VERSION and document migration notes in docs/CONTRACT_MIGRATIONS.md.

## Acceptance criteria

- [ ] VERSION in contracts/keeper-registry/src/constants.rs is incremented with a version history bullet listing E23 additions.
- [ ] VERSION in contracts/treasury/src/constants.rs is incremented with a version history bullet covering distribute_balance and two-step admin.
- [ ] docs/CONTRACT_MIGRATIONS.md and docs/UPGRADE_CHECKLIST.md document the v7-to-v8 upgrade path.

## Files

- `contracts/keeper-registry/src/constants.rs`
- `contracts/treasury/src/constants.rs`
- `docs/CONTRACT_MIGRATIONS.md`
- `docs/UPGRADE_CHECKLIST.md`
