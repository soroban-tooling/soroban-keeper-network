---
title: "feat(sdk-ts): ensure full staking, appeal, and execution dispute exports and edge-case coverage"
labels: [ts-sdk, staking, enhancement, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

While disputeExecution, resolveExecutionDispute, raiseSlashAppeal, and resolveSlashAppeal are implemented in src/methods/staking.ts and on KeeperRegistryClient, verify and complete their top-level exports in src/index.ts, ensure pendingReward and slashHistory handle empty/null responses uniformly, and expand unit coverage for v7 bounded pending credits.

## Acceptance criteria

- [ ] src/index.ts exports disputeExecution, resolveExecutionDispute, raiseSlashAppeal, resolveSlashAppeal, and all parameter/record types from src/methods/staking.ts.
- [ ] pendingReward returns [] cleanly on null/empty results and decodes PendingCredit fields (taskId, amount, unlockLedger, disputed) with correct types.
- [ ] test/staking.test.ts covers execution dispute lifecycle, appeal resolution, and TooManyPendingCredits rejections.

## Files

- `packages/sdk-ts/src/methods/staking.ts`
- `packages/sdk-ts/src/index.ts`
- `packages/sdk-ts/src/client.ts`
- `packages/sdk-ts/test/staking.test.ts`
