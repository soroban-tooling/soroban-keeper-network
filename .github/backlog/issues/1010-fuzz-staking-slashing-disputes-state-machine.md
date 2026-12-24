---
title: "test(fuzz): expand staking fuzz target for slashing, appeals, and execution disputes"
labels: [contract, staking, security, advanced]
epic: E34
wave: 9
depends_on: []
---

## Summary

contracts/keeper-registry/src/staking.rs added appeal windows, execution disputes, and bounded pending credits (MAX_PENDING_CREDITS) in v7 that exceed the original staking fuzz scope. Add a stateful fuzz target driving stake_deposit, initiate_unbond, withdraw_stake, slash, raise_slash_appeal, resolve_slash_appeal, dispute_execution, and resolve_execution_dispute.

## Acceptance criteria

- [ ] New staking_disputes fuzz target asserts invariants I-9, I-10, and I-11 after every random action sequence
- [ ] Slashing from active stake plus pending unbond never underflows or exceeds total bonded balance
- [ ] PendingReward entries never exceed MAX_PENDING_CREDITS and matured credits finalize accurately during execute_task and withdraw_rewards

## Files

- `fuzz/fuzz_targets/staking_disputes.rs`
- `fuzz/Cargo.toml`
- `contracts/keeper-registry/src/staking.rs`
