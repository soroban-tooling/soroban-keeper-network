---
title: "refactor(bot-v2): consolidate bot/executors.js into TypeScript src/executors/registry.ts"
labels: [keeper-bot, enhancement, good-first-issue]
epic: E27
wave: 7
depends_on: []
---

## Summary

Unify task-type detection and off-chain executor dispatch by merging any remaining helpers in examples/keeper-bot-v2/bot/executors.js into examples/keeper-bot-v2/src/executors/registry.ts and src/executors/interface.ts. Eliminate duplicate TtlExtensionExecutor and SimulatedExecutor definitions.

## Acceptance criteria

- [ ] Ensure ExecutorRegistry supports calldata-based task-type resolution and simulates or dispatches all built-in executors
- [ ] Remove dependency on bot/executors.js and verify executor unit tests pass under vitest

## Files

- `examples/keeper-bot-v2/src/executors/registry.ts`
- `examples/keeper-bot-v2/src/executors/interface.ts`
- `examples/keeper-bot-v2/bot/executors.js`
