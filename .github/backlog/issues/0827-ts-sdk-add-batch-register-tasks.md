---
title: "feat(sdk-ts): add batchRegisterTasks method to KeeperRegistryClient"
labels: [ts-sdk, enhancement, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

KeeperRegistryClient lacks a typed wrapper for batch_register_tasks despite the contract supporting atomic batch registration since VERSION 3 (and condition/verifier fields since VERSION 6). Implement batchRegisterTasks in src/methods/batchRegister.ts and expose it on KeeperRegistryClient with local parameter validation and proper ScMap BatchTaskParams encoding.

## Acceptance criteria

- [ ] BatchTaskParams interface includes taskType, calldata, reward, deadline, ttlLedgers, lockLedgers, and optional verifier and condition.
- [ ] ScVal encoding builds ScMap entries in exact alphabetical key order (calldata, condition, deadline, lock_ledgers, reward, task_type, ttl_ledgers, verifier) with task_type encoded as u32.
- [ ] Local pre-validation checks non-empty batch, calldata/lock/ttl bounds, and positive maxTotalReward before simulation.
- [ ] Unit tests verify BatchTaskParams XDR encoding, empty/oversized batch errors, and returned taskId array decoding.

## Files

- `packages/sdk-ts/src/methods/batchRegister.ts`
- `packages/sdk-ts/src/client.ts`
- `packages/sdk-ts/src/types.ts`
- `packages/sdk-ts/src/index.ts`
