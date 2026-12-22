---
title: "test(fuzz): replace stub treasury fuzzer with live contract conservation target"
labels: [contract, testing, security, advanced]
epic: E34
wave: 9
depends_on: []
---

## Summary

The existing fuzz target in fuzz/fuzz_targets/treasury_distribution.rs only models standalone division math and never invokes the compiled Treasury contract. Wire keeper-treasury into fuzz/Cargo.toml and drive stateful sequences of add_recipient, update_recipient_shares, remove_recipient, distribute, and withdraw against a mock token while asserting the T-1 solvency invariant.

## Acceptance criteria

- [ ] fuzz/Cargo.toml includes keeper-treasury as a dependency and builds treasury_distribution cleanly
- [ ] Arbitrary operation sequences exercise distribute, withdraw, and recipient share updates against live Soroban Env state
- [ ] Every fuzz iteration asserts token balance equals sum of recipient_balance entries plus accumulated rounding dust

## Files

- `fuzz/fuzz_targets/treasury_distribution.rs`
- `fuzz/Cargo.toml`
- `contracts/treasury/src/distribution.rs`
