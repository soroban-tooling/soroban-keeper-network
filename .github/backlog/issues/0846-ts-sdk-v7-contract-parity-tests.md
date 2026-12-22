---
title: "test(sdk-ts): add comprehensive v7 ABI parity and event round-trip test suite"
labels: [ts-sdk, testing, correctness, intermediate]
epic: E28
wave: 8
depends_on: [0823, 0824, 0827, 0834, 0835, 0836]
---

## Summary

Expand packages/sdk-ts/test/ and fakeRpc.ts to cover every v7 KeeperRegistry, Treasury, and Governance method, error code, and event decoder added in E28. Verify wire-level XDR arguments and ScVal responses match the compiled Rust contract shapes.

## Acceptance criteria

- [ ] fakeRpc.ts, fakeRegistry.ts, fakeTreasury.ts, and fakeGovernance.ts simulate v7 contract signatures including ReputationRecord, PendingReward finalization, batch_register_tasks, and 17 governance errors.
- [ ] Event test suite decodes synthetic XDR frames for every registry, treasury, and governance topic pair.
- [ ] npm test and npm run test:coverage in packages/sdk-ts pass with all new suites green.

## Files

- `packages/sdk-ts/test/support/fakeRpc.ts`
- `packages/sdk-ts/test/support/fakeRegistry.ts`
- `packages/sdk-ts/test/support/fakeGovernance.ts`
- `packages/sdk-ts/test/views.test.ts`
- `packages/sdk-ts/src/events.test.ts`
