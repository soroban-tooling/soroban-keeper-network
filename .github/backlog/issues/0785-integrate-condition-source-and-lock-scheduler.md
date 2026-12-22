---
title: "feat(bot-v2): wire ConditionAwareTaskSource and LockWindowScheduler into candidate discovery"
labels: [keeper-bot, enhancement, performance, intermediate]
epic: E27
wave: 7
depends_on: [0773, 0783]
---

## Summary

Wire ConditionAwareTaskSource (src/task_source.ts) and LockWindowScheduler (src/scheduling.ts) into KeeperBotV2's discovery pipeline so ConditionNotMet tasks back off cleanly and claimed tasks expiring their lock window are scheduled for targeted re-evaluation.

## Acceptance criteria

- [ ] Feed observed ConditionNotMet and TaskClaimed events into ConditionAwareTaskSource and LockWindowScheduler
- [ ] Re-evaluate tasks immediately when their lock window unlocks at claimLedger + lockLedgers instead of scanning blindly
- [ ] Tests verify deferred tasks skip RPC is_claimable polling until backoff expires

## Files

- `examples/keeper-bot-v2/src/task_source.ts`
- `examples/keeper-bot-v2/src/scheduling.ts`
- `examples/keeper-bot-v2/src/index.ts`
