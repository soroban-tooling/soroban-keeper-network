---
title: "test(governance-token): add exact cliff boundary and vesting transfer tests"
labels: [contract, testing, correctness, good-first-issue]
epic: E24
wave: 6
depends_on: [0646, 0654]
---

## Summary

contracts/governance-token/src/test.rs should verify exact timestamp boundaries around TEAM_CLIFF_SECONDS and TEAM_VESTING_SECONDS, ensuring zero tokens vest at cliff - 1, linear vesting starts at exact cliff, and full allocation unlocks at total_duration without rounding loss or overflow.

## Acceptance criteria

- [ ] Test asserts vested_balance == 0 at start_time + TEAM_CLIFF_SECONDS - 1 and spendable_balance == 0.
- [ ] Test asserts non-zero linear vested_balance at exact start_time + TEAM_CLIFF_SECONDS and allows transferring up to spendable_balance.
- [ ] Test asserts unvested_balance == 0 and full balance is transferable at start_time + TEAM_VESTING_SECONDS.

## Files

- `contracts/governance-token/src/lib.rs`
- `contracts/governance-token/src/test.rs`
