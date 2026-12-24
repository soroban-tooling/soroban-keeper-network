---
title: "test(mutation): run cargo-mutants on treasury contract and close surviving mutants"
labels: [contract, testing, correctness, intermediate]
epic: E34
wave: 9
depends_on: [1012]
---

## Summary

contracts/treasury handles pro-rata fee distribution and admin recipient management in distribution.rs, admin.rs, and internal.rs. Execute cargo-mutants against keeper-treasury and strengthen unit tests in contracts/treasury/src/test/ until all meaningful arithmetic, boundary, and auth mutants are killed.

## Acceptance criteria

- [ ] cargo-mutants baseline completes on contracts/treasury with results appended to docs/MUTATION_TESTING.md
- [ ] Surviving mutants in distribute, withdraw, and recipient share validation are eliminated with targeted assertions
- [ ] All existing and newly added tests pass under cargo test -p keeper-treasury

## Files

- `contracts/treasury/src/distribution.rs`
- `contracts/treasury/src/admin.rs`
- `contracts/treasury/src/internal.rs`
- `docs/MUTATION_TESTING.md`
