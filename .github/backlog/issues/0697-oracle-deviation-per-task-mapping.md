---
title: "feat(oracle-deviation): support per-task deviation configs and reference snapshots"
labels: [contract, oracle, enhancement, intermediate]
epic: E25
wave: 6
depends_on: [0692]
---

## Summary

OracleDeviationCondition stores a single DeviationConfig in instance storage, forcing users to deploy a new contract instance for every deviation-triggered task. Add persistent DataKey::TaskConfig(u64) and set_task_deviation(owner, task_id, oracle, asset, max_age_seconds, basis_points) capturing each task's live reference price on registration.

## Acceptance criteria

- [ ] set_task_deviation authenticates owner, validates 1..=BPS_SCALE and max_age_seconds, captures reference_price via read_normalized, and stores DataKey::TaskConfig(task_id) with Persistent TTL extension.
- [ ] is_met(task_id) evaluates the task-specific DeviationConfig if set, or the global instance config otherwise.
- [ ] Tests cover multiple independent task_ids tracking distinct assets and basis-point triggers on one contract.

## Files

- `contracts/conditions/oracle-deviation/src/lib.rs`
- `contracts/conditions/oracle-deviation/src/test.rs`
