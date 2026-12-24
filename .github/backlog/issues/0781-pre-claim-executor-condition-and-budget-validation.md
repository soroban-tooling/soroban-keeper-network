---
title: "fix(bot-v2): validate executor availability, is_claimable, and combined claim+exec spend before claiming"
labels: [keeper-bot, bug, correctness, intermediate]
epic: E27
wave: 7
depends_on: [0772, 0780]
---

## Summary

Fix the ordering bug where the bot checks only estClaimFee and submits claim_task before verifying that a registered off-chain executor exists, that the task is currently claimable, and that combined claim + execute fees fit within maxRoundSpendStroops. Claiming without an executor or execution budget locks the task uselessly until expiry and risks reputation penalties.

## Acceptance criteria

- [ ] Check ExecutorRegistry.hasExecutor(taskType) before reserving budget or submitting claim_task
- [ ] Reserve combined estClaimFee + estExecFee + estVerifierFee atomically before claim_task rather than checking execution budget after claiming
- [ ] Skip tasks failing executor or condition pre-checks cleanly with typed skip reasons and metrics

## Files

- `examples/keeper-bot-v2/src/loop.ts`
- `examples/keeper-bot-v2/src/task_source.ts`
- `examples/keeper-bot-v2/src/executors/registry.ts`
