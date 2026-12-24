---
title: "fix(price-threshold): add #![no_std], #[contract], and #[contracterror] attributes"
labels: [contract, bug, tooling, good-first-issue]
epic: E25
wave: 6
depends_on: []
---

## Summary

contracts/conditions/price-threshold/src/lib.rs lacks #![no_std], #[contract] on PriceThresholdCondition, and #[contracterror] on ConditionError, and uses Env::default() inside ConditionError::into_symbol, preventing the crate from compiling as a Soroban smart contract or WASM target.

## Acceptance criteria

- [ ] contracts/conditions/price-threshold/src/lib.rs adds #![no_std], #[contract] on PriceThresholdCondition, and #[contracterror] #[repr(u32)] on ConditionError.
- [ ] ConditionError::into_symbol using Env::default() is removed and replaced with standard contracterror discriminants.
- [ ] cargo check --package price-threshold-condition --target wasm32-unknown-unknown compiles without std errors.

## Files

- `contracts/conditions/price-threshold/src/lib.rs`
- `contracts/conditions/price-threshold/Cargo.toml`
