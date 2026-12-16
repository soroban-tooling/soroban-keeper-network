---
title: "test(keeper-registry): extend property tests to cover staking, disputes, and slashing invariants"
labels: [contract, testing, staking, advanced]
epic: E23
wave: 6
depends_on: [0612, 0613, 0615, 0620]
---

## Summary

contracts/keeper-registry/src/test/property.rs currently exercises task registration, claiming, execution, cancellation, expiry, and fee sweeping, leaving staking, unbonding, slashing, appeals, and execution disputes uncovered by stateful proptest sequences. Extend Step and assert_solvent in invariants.rs to cover all E06/E07 state transitions.

## Acceptance criteria

- [ ] contracts/keeper-registry/src/test/property.rs Step enum includes StakeDeposit, InitiateUnbond, WithdrawStake, Slash, RaiseAppeal, ResolveAppeal, DisputeExecution, and ResolveDispute.
- [ ] invariants::assert_all passes after every random step, verifying I-1 solvency across bonded stake, unbonding requests, pending credits, rewards, fees, and open escrow.
- [ ] Property suite runs with dispute_window > 0 and min_stake > 0 configurations.

## Files

- `contracts/keeper-registry/src/invariants.rs`
- `contracts/keeper-registry/src/test/property.rs`
