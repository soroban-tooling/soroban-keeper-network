---
title: "feat(ts-sdk): add Treasury distribute_balance and two-step admin SDK methods"
labels: [ts-sdk, enhancement, intermediate]
epic: E23
wave: 6
depends_on: [0605, 0622, 0623, 0626]
---

## Summary

packages/sdk-ts/src/treasury/client.ts and packages/sdk-ts/src/methods/admin.ts do not yet expose Treasury::distribute_balance, unallocated_balance, propose_admin, accept_admin, or KeeperRegistry::matured_pending_rewards. Update TypeScript SDK clients, scval encoders, and fake-RPC unit tests.

## Acceptance criteria

- [ ] packages/sdk-ts/src/treasury/client.ts exposes distributeBalance, unallocatedBalance, proposeAdmin, acceptAdmin, and pendingAdmin.
- [ ] packages/sdk-ts/src/methods/admin.ts and views.ts expose proposeAdmin, acceptAdmin, and maturedPendingRewards.
- [ ] packages/sdk-ts/test/treasury.test.ts and test/admin.test.ts pass with updated ScVal encoding assertions.

## Files

- `packages/sdk-ts/src/treasury/client.ts`
- `packages/sdk-ts/src/treasury/scval.ts`
- `packages/sdk-ts/src/methods/admin.ts`
- `packages/sdk-ts/src/methods/views.ts`
- `packages/sdk-ts/test/treasury.test.ts`
