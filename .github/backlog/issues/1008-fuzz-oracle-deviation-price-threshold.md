---
title: "test(fuzz): add fuzz target for oracle-deviation and price-threshold condition bounds"
labels: [contract, oracle, testing, advanced]
epic: E34
wave: 9
depends_on: []
---

## Summary

Both contracts/conditions/oracle-deviation/src/lib.rs and contracts/conditions/price-threshold/src/lib.rs interpret Reflector prices via contracts/oracle-client/src/lib.rs and expose critical claim-gating predicates. Add a fuzz target feeding arbitrary decimals, negative/zero prices, stale timestamps, and basis-point configurations into initialize, is_met, and check.

## Acceptance criteria

- [ ] Fuzz target exercises read_normalized, OracleDeviationCondition::is_met, and PriceThresholdCondition::check against mock oracle responses
- [ ] Stale, missing, or negative oracle prices deterministically return false without panicking or overflowing U256/i128 math
- [ ] Basis-point boundary cases at 0 and 10_000 bps match reference specification arithmetic

## Files

- `fuzz/fuzz_targets/oracle_conditions.rs`
- `fuzz/Cargo.toml`
- `contracts/conditions/oracle-deviation/src/lib.rs`
- `contracts/conditions/price-threshold/src/lib.rs`
