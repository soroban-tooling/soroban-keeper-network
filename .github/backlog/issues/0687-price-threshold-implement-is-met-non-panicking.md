---
title: "fix(price-threshold): replace panicking check() with non-panicking is_met(task_id)"
labels: [contract, bug, correctness, intermediate]
epic: E25
wave: 6
depends_on: [0686]
---

## Summary

PriceThresholdCondition in contracts/conditions/price-threshold/src/lib.rs exposes check(env) with zero parameters instead of ITaskCondition::is_met(env, task_id), and panics via panic_with_error! and .unwrap() when uninitialized or when the oracle call fails, violating Soroban condition panic-isolation guidelines and breaking KeeperRegistry::claim_task.

## Acceptance criteria

- [ ] PriceThresholdCondition implements pub fn is_met(env: Env, task_id: u64) -> bool instead of check().
- [ ] is_met fails closed by returning false cleanly (never panicking or using unwrap) if uninitialized or if the oracle sub-call errors.
- [ ] contracts/conditions/price-threshold/src/test.rs verifies is_met returns false when uninitialized or when the oracle reverts.

## Files

- `contracts/conditions/price-threshold/src/lib.rs`
- `contracts/conditions/price-threshold/src/test.rs`
