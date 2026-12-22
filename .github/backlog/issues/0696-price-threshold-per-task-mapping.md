---
title: "feat(price-threshold): support per-task price thresholds keyed by task_id"
labels: [contract, oracle, enhancement, intermediate]
epic: E25
wave: 6
depends_on: [0689, 0693]
---

## Summary

Currently PriceThresholdCondition only stores one global oracle, asset, and threshold per contract deployment. Add persistent per-task configuration DataKey::TaskConfig(u64) via set_task_condition so a single deployed PriceThresholdCondition contract can evaluate independent assets, directions, and thresholds per task_id.

## Acceptance criteria

- [ ] set_task_condition(owner, task_id, oracle, asset, threshold, direction, max_age_seconds) requires owner auth, validates max_age_seconds and threshold, and persists DataKey::TaskConfig(task_id) with TTL extension.
- [ ] is_met(task_id) evaluates the per-task config when present and falls back to global config when initialized.
- [ ] Tests verify independent tasks with different assets and directions on a single contract instance.

## Files

- `contracts/conditions/price-threshold/src/lib.rs`
- `contracts/conditions/price-threshold/src/test.rs`
