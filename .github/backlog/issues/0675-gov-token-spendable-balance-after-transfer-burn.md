---
title: "fix(governance-token): prevent unvested_balance accounting bugs after partial transfers or burns"
labels: [contract, bug, correctness, intermediate]
epic: E24
wave: 6
depends_on: [0646, 0674]
---

## Summary

In contracts/governance-token/src/lib.rs, spendable_balance computes balance - (schedule.total_amount - vested), and unvested_balance returns schedule.total_amount - vested even if the vesting account received additional external tokens or burned vested tokens. Ensure unvested tokens remain locked while externally transferred-in tokens remain spendable.

## Acceptance criteria

- [ ] When core_team receives extra unlocked KPRS tokens via transfer, spendable_balance includes those unlocked tokens while unvested_balance stays locked.
- [ ] Burning vested tokens reduces balance and total_supply without locking previously vested amounts or unlocking unvested amounts.
- [ ] Unit tests in contracts/governance-token/src/test.rs cover mixed vesting + external transfer + burn sequences.

## Files

- `contracts/governance-token/src/lib.rs`
- `contracts/governance-token/src/test.rs`
