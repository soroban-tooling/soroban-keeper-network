---
title: "test(governance-token): add proptest suite for supply conservation and checkpoint monotonicity"
labels: [contract, testing, security, advanced]
epic: E24
wave: 6
depends_on: [0645, 0651, 0655]
---

## Summary

contracts/governance-token lacks property-based testing over randomized token operations. Add proptest to contracts/governance-token/Cargo.toml dev-dependencies and verify conservation of total_supply, self-transfer invariance, vesting lock enforcement, and historical balance_at accuracy across random ledger jumps.

## Acceptance criteria

- [ ] proptest drives random sequences of approve, transfer (including from == to), transfer_from, burn, burn_from, and ledger advances.
- [ ] Invariant checks assert sum(balance(addr)) == total_supply() and balance(core_team) >= unvested_balance(core_team) after every step.
- [ ] Historical balance_at queries match the recorded balance snapshot at every past ledger.

## Files

- `contracts/governance-token/Cargo.toml`
- `contracts/governance-token/src/test.rs`
