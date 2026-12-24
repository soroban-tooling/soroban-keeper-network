---
title: "feat(keeper-registry): add matured_pending_rewards and total_pending_rewards views"
labels: [contract, enhancement, staking, good-first-issue]
epic: E23
wave: 6
depends_on: []
---

## Summary

Keeper bots and dashboards can read KeeperRegistry::pending_reward to obtain the Vec<PendingCredit>, but must re-implement unlock_ledger and disputed filtering off-chain to know how much can currently be finalized via withdraw_rewards. Add read-only matured_pending_rewards and total_pending_rewards views in contracts/keeper-registry/src/views.rs.

## Acceptance criteria

- [ ] matured_pending_rewards(keeper) sums net_reward for all undisputed PendingCredit entries where current_ledger >= unlock_ledger using checked_add.
- [ ] total_pending_rewards(keeper) returns (undisputed_locked, disputed_amount, matured_amount) without modifying storage or TTL.
- [ ] Unit tests in contracts/keeper-registry/src/test/staking.rs cover empty, locked, matured, and disputed credit mixes.

## Files

- `contracts/keeper-registry/src/views.rs`
- `contracts/keeper-registry/src/test/staking.rs`
