---
title: "test(fuzz): add fuzz target for time-window condition inclusive timestamp boundaries"
labels: [contract, testing, correctness, intermediate]
epic: E34
wave: 9
depends_on: []
---

## Summary

contracts/conditions/time-window/src/lib.rs gates task claiming on ledger timestamps between start and end bounds. Add a fuzz target testing initialize and check across arbitrary u64 timestamps, inverted bounds, uninitialized contracts, and u64::MAX boundary values.

## Acceptance criteria

- [ ] Fuzz target time_window_condition is registered in fuzz/Cargo.toml and invokes TimeWindowCondition directly
- [ ] check returns true if and only if contract is initialized and start <= ledger_timestamp <= end
- [ ] Invalid initialization windows reject deterministically with ConditionError without storing partial state

## Files

- `fuzz/fuzz_targets/time_window_condition.rs`
- `fuzz/Cargo.toml`
- `contracts/conditions/time-window/src/lib.rs`
