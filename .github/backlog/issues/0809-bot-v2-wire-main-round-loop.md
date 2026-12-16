---
title: "feat(keeper-bot-v2): wire RPC polling, claiming, and execution in KeeperBotV2.runRound"
labels: [keeper-bot, enhancement, performance, advanced]
epic: E27
wave: 7
depends_on: [0805, 0806, 0807, 0808]
---

## Summary

KeeperBotV2.runRound in examples/keeper-bot-v2/src/index.ts and processRound in examples/keeper-bot-v2/src/loop.ts are currently no-op placeholders that only record zero evaluations. Wire task discovery from RPC/indexer, oracle condition pre-checking, profitability ranking, concurrent claim/execute dispatch via AccountPool, TaskStateStore deduplication, and automatic reward withdrawal.

## Acceptance criteria

- [ ] KeeperBotV2.runRound fetches pending tasks via task_source, filters already-processed IDs from TaskStateStore, and pre-checks oracle conditions.
- [ ] Selected candidates from evaluateAndRankCandidates are dispatched concurrently up to maxConcurrentTasks using distinct SigningAccount instances from AccountPool (released in finally blocks).
- [ ] Ambiguous outcomes and processed tasks are persisted to PostgreSQL via TaskStateStore when persistenceEnabled is true, and Prometheus counters/histograms are updated.
- [ ] Integration tests in examples/keeper-bot-v2/test/integration.test.ts verify end-to-end discovery, ranking, claim, execution, and withdrawal.

## Files

- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/loop.ts`
- `examples/keeper-bot-v2/src/task_source.ts`
- `examples/keeper-bot-v2/src/accounts.ts`
- `examples/keeper-bot-v2/src/db/store.ts`
