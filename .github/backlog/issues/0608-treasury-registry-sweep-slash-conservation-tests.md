---
title: "test(treasury): verify registry sweep_fees and slash conservation with distribute_balance"
labels: [contract, testing, security, intermediate]
epic: E23
wave: 6
depends_on: [0606, 0607]
---

## Summary

Existing conservation tests in contracts/treasury/src/test/conservation.rs and contracts/keeper-registry/src/test/withdraw.rs only exercise Treasury::distribute where funds are pulled from a caller, leaving the real sweep_fees and slash direct-transfer path unverified end-to-end. Add integration and property tests verifying that swept fees and slashed stakes sent to the Treasury address are fully claimable via distribute_balance and withdraw with zero stranded stroops beyond floor-division dust.

## Acceptance criteria

- [ ] contracts/keeper-registry/src/test/withdraw.rs includes an end-to-end test routing sweep_fees and slash directly to Treasury followed by distribute_balance and recipient withdraw.
- [ ] contracts/treasury/src/test/conservation.rs proptest includes direct token transfers plus distribute_balance steps and asserts token.balance(treasury) == total_unwithdrawn + unallocated_balance.
- [ ] Repeated distribute_balance calls cannot double-credit already-allocated recipient balances.

## Files

- `contracts/treasury/src/test/conservation.rs`
- `contracts/treasury/src/test/distribution.rs`
- `contracts/keeper-registry/src/test/withdraw.rs`
