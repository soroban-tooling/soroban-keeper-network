---
title: "feat(time-window): support per-task time windows keyed by task_id"
labels: [contract, enhancement, intermediate]
epic: E25
wave: 6
depends_on: [0685, 0691]
---

## Summary

Deploying a separate TimeWindowCondition contract instance for every scheduled task wastes Soroban deployment fees and state bloat. Extend TimeWindowCondition to support persistent per-task windows DataKey::TaskWindow(u64) set via set_task_window(owner, task_id, start, end) so one singleton condition contract can serve many tasks via is_met(task_id).

## Acceptance criteria

- [ ] set_task_window(owner, task_id, start, end) authenticates owner, validates end > start, rejects overwriting an already-configured task_id (or restricts updates to the original owner), and extends Persistent TTL.
- [ ] is_met(task_id) checks DataKey::TaskWindow(task_id) first and falls back to global Start/End config if initialized.
- [ ] Unit tests verify multiple tasks on one TimeWindowCondition instance evaluate independent windows accurately.

## Files

- `contracts/conditions/time-window/src/lib.rs`
- `contracts/conditions/time-window/src/test.rs`
