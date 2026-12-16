---
title: "test(fuzz): add stateful fuzz target for KPRS vesting and checkpoint conservation"
labels: [contract, testing, security, advanced]
epic: E34
wave: 9
depends_on: []
---

## Summary

contracts/governance-token/src/lib.rs currently reports zero standalone fuzz coverage for vesting schedules, spendable balance bounds, and historical balance_at checkpoints. Add a fuzz target executing initialize, transfer, transfer_from, approve, burn, and burn_from across arbitrary ledger timestamps and vesting cliffs.

## Acceptance criteria

- [ ] fuzz/Cargo.toml adds keeper-governance-token and a governance_token_vesting fuzz target
- [ ] Every step asserts vested_balance plus unvested_balance equals balance and spendable_balance never exceeds vested_balance
- [ ] Sum of all account balances equals total_supply minus burned tokens and balance_at returns monotonic historical snapshots

## Files

- `fuzz/fuzz_targets/governance_token_vesting.rs`
- `fuzz/Cargo.toml`
- `contracts/governance-token/src/lib.rs`
