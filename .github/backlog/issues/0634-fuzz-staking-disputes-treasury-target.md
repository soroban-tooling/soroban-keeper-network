---
title: "test(fuzz): add combined staking, disputes, and treasury distribution fuzz target"
labels: [contract, testing, security, advanced]
epic: E23
wave: 6
depends_on: [0608, 0633]
---

## Summary

Existing fuzz targets in fuzz/fuzz_targets/staking.rs and treasury_distribution.rs test isolated arithmetic rather than cross-contract token flows between KeeperRegistry and Treasury. Add a stateful libFuzzer target in fuzz/fuzz_targets/staking_disputes_treasury.rs exercising real contract invocations and verifying combined registry + treasury solvency.

## Acceptance criteria

- [ ] fuzz/fuzz_targets/staking_disputes_treasury.rs is registered as a [[bin]] target in fuzz/Cargo.toml.
- [ ] The target drives randomized sequences of register, claim, execute, dispute, slash, appeal, sweep_fees, Treasury::distribute_balance, and withdraw.
- [ ] Combined registry + treasury token conservation holds across every generated input sequence.

## Files

- `fuzz/fuzz_targets/staking_disputes_treasury.rs`
- `fuzz/Cargo.toml`
- `fuzz/fuzz_targets/staking.rs`
