---
title: "feat(bot-v2): implement KeeperBotV2.runRound() in src/index.ts wired to RPC/indexer and processRound()"
labels: [keeper-bot, enhancement, advanced]
epic: E27
wave: 7
depends_on: [0782]
---

## Summary

Replace the empty KeeperBotV2.runRound() stub in examples/keeper-bot-v2/src/index.ts (currently only calling metrics.recordEvaluation(0) and doing no work) with live task discovery, contract metadata loading, processRound() execution, and outcome persistence.

## Acceptance criteria

- [ ] Fetch open/pending candidate tasks and live registry config (fee_bps, min_stake, paused) at the start of runRound()
- [ ] Guard against overlapping rounds if pollIntervalMs elapses before an active round finishes
- [ ] Update metrics and TaskStateStore after each round and verify --once CLI mode runs one full real round and exits cleanly

## Files

- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/loop.ts`
- `examples/keeper-bot-v2/src/task_source.ts`
