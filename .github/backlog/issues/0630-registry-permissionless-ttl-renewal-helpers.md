---
title: "feat(keeper-registry): add permissionless renew_task_ttl and renew_keeper_ttl helpers"
labels: [contract, enhancement, observability, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

A keeper or task owner who leaves rewards, stake, or a long-lived task untouched cannot extend Persistent storage TTL without calling a mutating lifecycle entry point, risking ledger archival and RestoreFootprint friction. Add side-effect-controlled permissionless TTL renewal entry points (renew_task_ttl and renew_keeper_ttl) for active tasks and non-zero keeper balances/stakes.

## Acceptance criteria

- [ ] renew_task_ttl(task_id) bumps instance TTL and extends DataKey::Task(task_id) TTL for Pending or Claimed tasks without altering task fields.
- [ ] renew_keeper_ttl(keeper) extends TTL on existing KeeperReward, KeeperStake, UnbondRequest, PendingReward, and ReputationRecord entries if present.
- [ ] contracts/keeper-registry/src/test/ttl.rs verifies both helpers keep entries unarchived across long ledger jumps.

## Files

- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/test/ttl.rs`
