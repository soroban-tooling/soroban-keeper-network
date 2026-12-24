---
title: "refactor(bot-v2): migrate ShutdownCoordinator from bot/shutdown.js into src/shutdown.ts"
labels: [keeper-bot, enhancement, good-first-issue]
epic: E27
wave: 7
depends_on: []
---

## Summary

Port ShutdownCoordinator from examples/keeper-bot-v2/bot/shutdown.js into examples/keeper-bot-v2/src/shutdown.ts so KeeperBotV2 can track in-flight claim/execute workers and await bounded graceful drain on SIGTERM/SIGINT.

## Acceptance criteria

- [ ] Create examples/keeper-bot-v2/src/shutdown.ts supporting worker registration, drain timeout, and force-abort status
- [ ] Migrate test/shutdown.test.js cases to TypeScript Vitest tests and confirm clean pass

## Files

- `examples/keeper-bot-v2/src/shutdown.ts`
- `examples/keeper-bot-v2/bot/shutdown.js`
- `examples/keeper-bot-v2/test/shutdown.test.ts`
