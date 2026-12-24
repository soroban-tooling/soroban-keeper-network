---
title: "fix(sdk-ts): export useClaimTask, useExecuteTask, and useIsClaimable from react entrypoint"
labels: [ts-sdk, bug, dashboard, good-first-issue]
epic: E28
wave: 8
depends_on: []
---

## Summary

useClaimTask.ts, useExecuteTask.ts, and useIsClaimable.ts exist in packages/sdk-ts/src/react/ with implementations and tests, but packages/sdk-ts/src/react/index.ts fails to re-export any of them. Export all three hooks and their TypeScript types from src/react/index.ts and align error normalization and reset behavior.

## Acceptance criteria

- [ ] packages/sdk-ts/src/react/index.ts exports useClaimTask, useExecuteTask, useIsClaimable, and their options/result types.
- [ ] useClaimTask and useExecuteTask expose { status, error, reset } matching useRegisterTask ergonomics.
- [ ] Unit tests verify imports from @soroban-keeper-network/sdk/react resolve all exported hooks and types.

## Files

- `packages/sdk-ts/src/react/index.ts`
- `packages/sdk-ts/src/react/useClaimTask.ts`
- `packages/sdk-ts/src/react/useExecuteTask.ts`
- `packages/sdk-ts/src/react/useIsClaimable.ts`
