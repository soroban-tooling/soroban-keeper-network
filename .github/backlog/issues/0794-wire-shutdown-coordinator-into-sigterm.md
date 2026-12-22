---
title: "feat(bot-v2): wire ShutdownCoordinator into SIGTERM/SIGINT handlers for bounded drain"
labels: [keeper-bot, correctness, intermediate]
epic: E27
wave: 7
depends_on: [0775, 0783]
---

## Summary

Update KeeperBotV2::stop() and signal handlers in examples/keeper-bot-v2/src/index.ts to use ShutdownCoordinator so SIGINT/SIGTERM stops scheduling new rounds, waits up to the configured drain timeout for active claim/execute workers, and flushes state before closing the database and metrics server.

## Acceptance criteria

- [ ] Prevent duplicate signal invocations during shutdown and stop scheduling new rounds immediately
- [ ] Await active in-flight task workers tracked by ShutdownCoordinator up to configurable shutdownDrainMs before closing DB/HTTP
- [ ] Integration test sends shutdown mid-round and confirms in-flight execution finishes and persists cleanly

## Files

- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/shutdown.ts`
- `examples/keeper-bot-v2/src/loop.ts`
