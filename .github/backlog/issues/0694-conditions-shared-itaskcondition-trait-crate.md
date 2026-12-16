---
title: "refactor(conditions): unify ITaskCondition trait across registry and condition contracts"
labels: [contract, enhancement, tooling, intermediate]
epic: E25
wave: 6
depends_on: [0685, 0687]
---

## Summary

contracts/keeper-registry/src/condition.rs defines ITaskCondition while contracts/conditions/time-window and price-threshold each define local ICondition traits with diverging signatures. Extract a lightweight shared crate at contracts/conditions/interface so the registry and every condition contract import the exact same ITaskCondition and TaskConditionClient definition.

## Acceptance criteria

- [ ] New crate contracts/conditions/interface (added to Cargo.toml members) exports ITaskCondition and TaskConditionClient with fn is_met(env: Env, task_id: u64) -> bool.
- [ ] keeper-registry, time-window-condition, price-threshold-condition, and oracle-deviation-condition all re-export or depend on the shared trait crate without duplicating trait definitions.
- [ ] All workspace unit and integration tests pass with the shared interface.

## Files

- `Cargo.toml`
- `contracts/conditions/interface/Cargo.toml`
- `contracts/conditions/interface/src/lib.rs`
- `contracts/keeper-registry/src/condition.rs`
- `contracts/conditions/time-window/src/lib.rs`
- `contracts/conditions/price-threshold/src/lib.rs`
