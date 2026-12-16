---
title: "fix(treasury): enforce NotInitialized before every mutating Treasury call"
labels: [contract, correctness, testing, good-first-issue]
epic: E23
wave: 6
depends_on: [0605]
---

## Summary

While Treasury admin calls fail with NotInitialized via require_admin, Treasury::distribute_balance and Treasury::withdraw must also verify initialization cleanly via DataKey::Admin or reward_token before touching RecipientList or balances, and uninitialized behavior needs explicit regression tests matching keeper-registry's test/not_initialized.rs.

## Acceptance criteria

- [ ] require_initialized(&e)? is checked at the top of distribute, distribute_balance, and withdraw before any persistent storage read or write.
- [ ] Read-only views in contracts/treasury/src/views.rs continue returning harmless defaults (0, false, empty Vec, None) on an uninitialized Treasury.
- [ ] contracts/treasury/src/test/admin.rs tests every mutating Treasury entry point before initialize and asserts NotInitialized.

## Files

- `contracts/treasury/src/internal.rs`
- `contracts/treasury/src/distribution.rs`
- `contracts/treasury/src/test/admin.rs`
- `contracts/treasury/src/test/views.rs`
