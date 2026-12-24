---
title: "feat(bot-v2): implement indexer /v1/feeds/open-tasks discovery source with RPC fallback"
labels: [keeper-bot, indexer, performance, intermediate]
epic: E27
wave: 7
depends_on: [0783]
---

## Summary

Implement an indexer-backed CandidateTask source in examples/keeper-bot-v2/src/task_source.ts querying GET /v1/feeds/open-tasks (and falling back to direct Soroban RPC getEvents/get_tasks_range if INDEXER_URL is unset or unhealthy). Indexer discovery eliminates repeated full-window RPC event scans on every poll.

## Acceptance criteria

- [ ] Fetch open candidate tasks from configured INDEXER_URL with optional X-API-Key header and bounded timeout
- [ ] Automatically fall back to direct Soroban RPC event polling + batch get_tasks_range if the indexer is unreachable or lagging
- [ ] Add unit tests in src/task_source.test.ts covering indexer response parsing and RPC fallback behavior

## Files

- `examples/keeper-bot-v2/src/task_source.ts`
- `examples/keeper-bot-v2/src/task_source.test.ts`
- `examples/keeper-bot-v2/src/config.ts`
