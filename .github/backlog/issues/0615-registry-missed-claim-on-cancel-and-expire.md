---
title: "fix(keeper-registry): record missed claim on lock-expired cancel_task and expire_task"
labels: [contract, bug, correctness, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

In contracts/keeper-registry/src/task.rs, claim_task calls record_missed_claim when a second keeper re-claims a Claimed task after lock_expired, but cancel_task (when cancelling a lock-expired Claimed task) and expire_task (when expiring a Claimed task past deadline) omit record_missed_claim. Keepers who abandon claimed tasks avoid any reputation penalty whenever the task is cancelled or expired before another keeper steals the claim.

## Acceptance criteria

- [ ] cancel_task calls record_missed_claim(&e, &claimer) when task.status == TaskStatus::Claimed and lock_expired is true.
- [ ] expire_task calls record_missed_claim(&e, &claimer) when task.status == TaskStatus::Claimed.
- [ ] Pending tasks cancelled or expired never record a missed claim, verified by tests in test/reputation.rs, test/cancel.rs, and test/expire.rs.

## Files

- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/test/reputation.rs`
- `contracts/keeper-registry/src/test/cancel.rs`
- `contracts/keeper-registry/src/test/expire.rs`
