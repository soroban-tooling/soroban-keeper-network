---
title: "fix(governance-token): enforce checked arithmetic across balance and vesting math"
labels: [contract, security, correctness, intermediate]
epic: E24
wave: 6
depends_on: []
---

## Summary

contracts/governance-token/src/lib.rs uses unchecked +, -, and * operators in transfer, transfer_from, burn, burn_from, spendable_balance, vested_balance, and unvested_balance. Under release overflow-checks = true, edge-case timestamps or large values panic-abort instead of returning a typed TokenError.

## Acceptance criteria

- [ ] TokenError::ArithmeticOverflow is added to contracts/governance-token/src/lib.rs (and documented in docs/ERRORS.md).
- [ ] All balance additions/subtractions and vesting duration calculations use checked_add, checked_sub, checked_mul, and checked_div (or saturating_sub where appropriate in read-only views).
- [ ] Unit tests verify timestamp < start_time and large-amount boundary conditions never panic.

## Files

- `contracts/governance-token/src/lib.rs`
- `contracts/governance-token/src/test.rs`
- `docs/ERRORS.md`
