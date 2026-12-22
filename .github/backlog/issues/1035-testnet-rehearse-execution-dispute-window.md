---
title: "test(testnet): rehearse execution dispute window and pending reward finalization"
labels: [contract, staking, testing, intermediate]
epic: E35
wave: 10
depends_on: [1032]
---

## Summary

v7 introduced bounded pending execution-dispute credits (MAX_PENDING_CREDITS) and dispute resolution on KeeperRegistry. Rehearse set_dispute_window, task execution into PendingReward, owner dispute_execution, multisig resolve_execution_dispute, and matured credit finalization via withdraw_rewards on testnet.

## Acceptance criteria

- [ ] Execution rewards remain locked in pending_reward during the configured dispute_window and unlock after maturity
- [ ] Upheld and rejected resolve_execution_dispute outcomes credit the owner or keeper and adjust fees_accrued accurately
- [ ] All dispute and RewardsFinalized events are verified on testnet explorer and indexer

## Files

- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/task.rs`
- `docs/ADMIN_OPERATIONS.md`
