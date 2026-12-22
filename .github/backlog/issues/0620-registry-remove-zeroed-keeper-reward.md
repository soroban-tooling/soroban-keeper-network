---
title: "fix(keeper-registry): remove KeeperReward storage entry on withdraw_rewards"
labels: [contract, performance, enhancement, good-first-issue]
epic: E23
wave: 6
depends_on: []
---

## Summary

KeeperRegistry::withdraw_rewards in contracts/keeper-registry/src/task.rs sets DataKey::KeeperReward(keeper) to 0i128 instead of removing the Persistent storage key. Leaving zeroed entries in Persistent state bloats ledger footprint and forces withdrawing keepers to pay write-entry rent on a defunct zero value.

## Acceptance criteria

- [ ] withdraw_rewards calls e.storage().persistent().remove(&key) instead of set(&key, &0i128) before transferring tokens.
- [ ] keeper_balance view still returns 0i128 for removed keys.
- [ ] contracts/keeper-registry/src/test/withdraw.rs asserts DataKey::KeeperReward(keeper) is absent in persistent storage after withdraw_rewards.

## Files

- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/test/withdraw.rs`
