---
title: "fix(governance-token): prevent infinite self-mint in transfer and transfer_from"
labels: [contract, bug, security, advanced]
epic: E24
wave: 6
depends_on: []
---

## Summary

In contracts/governance-token/src/lib.rs, GovernanceToken::transfer and transfer_from read both from_balance and to_balance upfront and then call set_balance(from, from_balance - amount) followed by set_balance(to, to_balance + amount). When from == to, the second write overwrites the first with balance + amount, allowing any token holder to mint arbitrary $KPRS tokens and seize 100% governance voting power.

## Acceptance criteria

- [ ] transfer and transfer_from short-circuit balance mutation when from == to after performing auth, non-negative amount, spendable_balance (vesting), balance, and (for transfer_from) allowance checks and deduction.
- [ ] Self-transfer does not change balance(from) or total_supply and still emits a valid transfer event (or rejects if amount > balance/spendable).
- [ ] Regression tests in contracts/governance-token/src/test.rs prove repeated transfer(a, a, bal) and transfer_from(s, a, a, bal) never increase balance or total supply.

## Files

- `contracts/governance-token/src/lib.rs`
- `contracts/governance-token/src/test.rs`
