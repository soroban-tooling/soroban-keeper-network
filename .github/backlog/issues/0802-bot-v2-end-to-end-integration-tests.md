---
title: "test(bot-v2): add end-to-end integration tests for round execution, finalization, and crash recovery"
labels: [keeper-bot, testing, correctness, intermediate]
epic: E27
wave: 7
depends_on: [0791, 0794, 0797]
---

## Summary

Expand examples/keeper-bot-v2/test/integration.test.ts to test the full TypeScript KeeperBotV2 lifecycle end to end using mocked Soroban RPC, TaskStateStore, AccountPool, WithdrawalManager, and ShutdownCoordinator.

## Acceptance criteria

- [ ] Cover discovery -> profitability/condition pre-check -> claim -> execute -> finalize -> withdraw in integration.test.ts
- [ ] Cover mid-round SIGTERM drain and restart recovery of interrupted Claimed tasks
- [ ] Verify all Vitest integration and unit suites pass in CI bot-v2 job

## Files

- `examples/keeper-bot-v2/test/integration.test.ts`
- `examples/keeper-bot-v2/test/readiness.test.ts`
