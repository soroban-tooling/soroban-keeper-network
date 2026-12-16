---
title: "fix(keeper-registry): enforce Executed status in dispute_execution and test full-queue partial finalization"
labels: [contract, bug, staking, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

KeeperRegistry::dispute_execution in contracts/keeper-registry/src/staking.rs does not explicitly verify task.status == TaskStatus::Executed before scanning PendingReward. In addition, partial finalization in add_pending_credit when credits.len() == MAX_PENDING_CREDITS with interleaved disputed, matured, and locked entries needs explicit edge-case coverage.

## Acceptance criteria

- [ ] dispute_execution checks task.status == TaskStatus::Executed and returns KeeperError::InvalidTaskStatus otherwise.
- [ ] When PendingReward holds MAX_PENDING_CREDITS with some disputed and some matured credits, execute_task finalizes only matured undisputed credits, retains disputed and unmatured entries, and appends the new credit.
- [ ] When all MAX_PENDING_CREDITS entries are disputed or unmatured, execute_task fails with TooManyPendingCredits without mutating state.

## Files

- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/internal.rs`
- `contracts/keeper-registry/src/test/staking.rs`
