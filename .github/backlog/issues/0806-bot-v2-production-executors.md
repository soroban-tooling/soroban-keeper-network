---
title: "feat(keeper-bot-v2): implement liquidation, oracle-push, DCA, and webhook executors"
labels: [keeper-bot, oracle, enhancement, advanced]
epic: E27
wave: 7
depends_on: [0805]
---

## Summary

KeeperBotV2 only registers stub TtlExtensionExecutor and SimulatedExecutor in examples/keeper-bot-v2/src/index.ts, leaving liquidation, oracle price push, liquidity rebalance/DCA, and custom webhook task types unhandled in production. Implement concrete TaskExecutor modules for each TaskType that decode calldata, invoke target Soroban contracts or signed HTTP webhooks with configured timeouts, and register them in ExecutorRegistry.

## Acceptance criteria

- [ ] LiquidationExecutor, OraclePricePushExecutor, LiquidityRebalanceExecutor, and CustomWebhookExecutor implement TaskExecutor with distinct taskType keys matching contract TaskType names.
- [ ] Each on-chain executor simulates the target Soroban invocation before submitting and enforces configured feeCeilingStroops before returning proof bytes.
- [ ] CustomWebhookExecutor validates HTTPS webhook allowlists, enforces request timeouts, and signs payloads with HMAC when configured.
- [ ] ExecutorRegistry registers enabled production executors at startup and unit tests cover success, revert, and timeout paths for each executor.

## Files

- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/executors/interface.ts`
- `examples/keeper-bot-v2/src/executors/registry.ts`
- `examples/keeper-bot-v2/src/types.ts`
