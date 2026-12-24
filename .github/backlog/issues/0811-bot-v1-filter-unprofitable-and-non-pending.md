---
title: "fix(keeper-bot): filter unprofitable tasks and check Pending status before off-chain execution"
labels: [keeper-bot, bug, correctness, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

evaluateCandidateBatch in examples/keeper-bot/index.js reads fullTask via get_task but never checks whether fullTask.status is Pending before executing off-chain work, and intentionally pushes unprofitable candidates into the returned list where keeperLoop claims them anyway. Skip non-Pending tasks before calling executeTaskOffChain and filter out candidates where profitCheck.profitable is false.

## Acceptance criteria

- [ ] evaluateCandidateBatch checks fullTask.status === 0 (TaskStatus.Pending) immediately after get_task and records a skip metric without running executeTaskOffChain for claimed, executed, cancelled, or expired tasks.
- [ ] Candidates with profitCheck.profitable === false are excluded from the returned list and recorded under metrics.recordSkip('unprofitable') (and logged as skip DecisionRecord in dry-run mode).
- [ ] Tests in examples/keeper-bot/test/profitability-matrix.test.js verify non-Pending and unprofitable tasks are never claimed.

## Files

- `examples/keeper-bot/index.js`
- `examples/keeper-bot/test/profitability-matrix.test.js`
- `examples/keeper-bot/test/dryrun.test.js`
