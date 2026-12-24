---
title: "fix(time-window): rename check entry point to is_met matching ITaskCondition"
labels: [contract, bug, correctness, good-first-issue]
epic: E25
wave: 6
depends_on: []
---

## Summary

KeeperRegistry::claim_task in contracts/keeper-registry/src/task.rs invokes TaskConditionClient::try_is_met(&task_id) defined in condition.rs, whereas contracts/conditions/time-window/src/lib.rs implements check(env, _task_id) instead of is_met(env, _task_id). Every task using TimeWindowCondition fails claim_task with KeeperError::ConditionNotMet.

## Acceptance criteria

- [ ] TimeWindowCondition exposes pub fn is_met(env: Env, task_id: u64) -> bool and removes check (or updates ICondition trait to is_met).
- [ ] contracts/conditions/time-window/src/test.rs invokes is_met and verifies integration with KeeperRegistry::claim_task.
- [ ] All boundary tests (before start, at start, inside window, at end, after end, uninitialized) pass.

## Files

- `contracts/conditions/time-window/src/lib.rs`
- `contracts/conditions/time-window/src/test.rs`
