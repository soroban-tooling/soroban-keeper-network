---
title: "test(keeper-registry): add E2E claim_task tests with time-window, price-threshold, deviation, and composite conditions"
labels: [contract, testing, oracle, advanced]
epic: E25
wave: 6
depends_on: [0685, 0689, 0692, 0698]
---

## Summary

contracts/keeper-registry/src/test/condition.rs only exercises inline mock condition contracts, never catching the TimeWindowCondition check vs is_met mismatch or PriceThresholdCondition signature incompatibility. Add end-to-end integration tests wiring real condition contract instances to KeeperRegistry::register_task and claim_task.

## Acceptance criteria

- [ ] contracts/keeper-registry/Cargo.toml adds dev-dependencies on time-window-condition, price-threshold-condition, oracle-deviation-condition, and composite-condition (with testutils).
- [ ] contracts/keeper-registry/src/test/condition.rs verifies claim_task succeeds when each condition is met and returns ConditionNotMet (leaving task Pending) when unmet or oracle data is stale.
- [ ] End-to-end composite AND (time-window + price-threshold) claim flow passes from register_task through execute_task.

## Files

- `contracts/keeper-registry/Cargo.toml`
- `contracts/keeper-registry/src/test/condition.rs`
- `contracts/conditions/time-window/src/test.rs`
- `contracts/conditions/price-threshold/src/test.rs`
- `contracts/conditions/oracle-deviation/src/test.rs`
