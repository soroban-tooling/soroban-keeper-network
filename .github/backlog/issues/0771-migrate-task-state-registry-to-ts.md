---
title: "refactor(bot-v2): migrate TaskStateRegistry from bot/state.js into TypeScript src/state.ts"
labels: [keeper-bot, correctness, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

Port TaskStatus and TaskStateRegistry from examples/keeper-bot-v2/bot/state.js to strongly typed examples/keeper-bot-v2/src/state.ts so the TypeScript loop in src/loop.ts can track per-task in-flight locks, claimed/executed transitions, and skip reasons without importing JS files.

## Acceptance criteria

- [ ] Create examples/keeper-bot-v2/src/state.ts with typed TaskStatus enum and TaskStateRegistry methods (tryAcquire, markClaimed, markExecuted, markSkipped, markFailed)
- [ ] Export state symbols from examples/keeper-bot-v2/src/index.ts and add unit tests covering concurrent tryAcquire exclusion

## Files

- `examples/keeper-bot-v2/src/state.ts`
- `examples/keeper-bot-v2/bot/state.js`
- `examples/keeper-bot-v2/src/index.ts`
