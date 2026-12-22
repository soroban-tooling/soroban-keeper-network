---
title: "fix(keeper-registry): revert reputation success when execution dispute is upheld"
labels: [contract, bug, staking, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

In contracts/keeper-registry/src/task.rs, execute_task calls record_success(&e, &keeper) immediately upon execution. When an owner later disputes the execution and the admin calls resolve_execution_dispute(..., uphold_dispute: true) in contracts/keeper-registry/src/staking.rs, the pending reward is forfeited to protocol fees but ReputationRecord.successes and score_bps remain permanently credited for the faulty execution.

## Acceptance criteria

- [ ] contracts/keeper-registry/src/reputation.rs adds a revert_success(&e, &keeper) helper that decrements successes via saturating_sub(1), recomputes score_bps, updates last_updated_ledger, and renews ReputationKey TTL.
- [ ] resolve_execution_dispute calls revert_success(&e, &keeper) when uphold_dispute is true, and leaves ReputationRecord untouched when uphold_dispute is false.
- [ ] contracts/keeper-registry/src/test/reputation.rs verifies score_bps and successes revert accurately after an upheld dispute.

## Files

- `contracts/keeper-registry/src/reputation.rs`
- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/test/reputation.rs`
