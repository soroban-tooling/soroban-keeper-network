---
title: "fix(governance-token): remove zeroed Allowance entries in transfer_from and burn_from"
labels: [contract, performance, correctness, good-first-issue]
epic: E24
wave: 6
depends_on: [0646]
---

## Summary

In contracts/governance-token/src/lib.rs, approve removes DataKey::Allowance when amount == 0, but transfer_from and burn_from call .unwrap() on DataKey::Allowance and persist AllowanceValue { amount: 0, ... } when an allowance is fully spent, leaving dead entries in Persistent storage.

## Acceptance criteria

- [ ] transfer_from and burn_from remove DataKey::Allowance when remaining_allowance == 0 and extend TTL when remaining_allowance > 0.
- [ ] Direct .unwrap() on DataKey::Allowance is replaced with .ok_or(TokenError::InsufficientAllowance)?.
- [ ] contracts/governance-token/src/test.rs asserts the Allowance storage key is removed after spending the full approved amount.

## Files

- `contracts/governance-token/src/lib.rs`
- `contracts/governance-token/src/test.rs`
