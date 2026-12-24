---
title: "fix(treasury): use overflow-safe scaling and dust preservation in distribute_balance"
labels: [contract, security, correctness, intermediate]
epic: E23
wave: 6
depends_on: [0605]
---

## Summary

In contracts/treasury/src/distribution.rs, amount.checked_mul(shares) can overflow i128 prematurely for large token supplies with 18 decimals or high MAX_TOTAL_SHARES weights, and rounding remainders in distribute_balance must remain unallocated so subsequent sweeps accumulate without loss. Use U256 (or u128/checked division) for intermediate multiplication and verify rounding dust remains in unallocated_balance.

## Acceptance criteria

- [ ] Pro-rata share calculation in distribute and distribute_balance computes (amount * shares) / total_shares using U256 without premature i128 overflow.
- [ ] When floor division leaves a remainder in distribute_balance, TotalUnwithdrawn increases strictly by credited_total so the remainder stays in unallocated_balance for future distributions.
- [ ] contracts/treasury/src/test/distribution.rs tests extreme i128 amounts and prime-share splits verifying zero overflow and exact dust retention.

## Files

- `contracts/treasury/src/distribution.rs`
- `contracts/treasury/src/test/distribution.rs`
