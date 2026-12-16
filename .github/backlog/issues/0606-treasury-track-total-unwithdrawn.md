---
title: "fix(treasury): track total_unwithdrawn liabilities on credit and withdraw"
labels: [contract, correctness, security, advanced]
epic: E23
wave: 6
depends_on: [0605]
---

## Summary

Without an O(1) aggregate liability counter, distribute_balance cannot safely separate unallocated swept funds from already-credited RecipientBalance amounts without iterating unbounded historical recipients. Update credit_recipient in contracts/treasury/src/internal.rs to increment DataKey::TotalUnwithdrawn with checked_add, and update Treasury::withdraw in contracts/treasury/src/distribution.rs to decrement it before transferring tokens.

## Acceptance criteria

- [ ] credit_recipient atomically increments DataKey::TotalUnwithdrawn by the exact amount added to RecipientBalance(recipient).
- [ ] Treasury::withdraw decrements DataKey::TotalUnwithdrawn by the withdrawn balance before calling reward_token.transfer (CEI-safe).
- [ ] TotalUnwithdrawn always equals the sum of all RecipientBalance entries across sequences of distribute, distribute_balance, and withdraw.

## Files

- `contracts/treasury/src/internal.rs`
- `contracts/treasury/src/distribution.rs`
- `contracts/treasury/src/types.rs`
- `contracts/treasury/src/views.rs`
