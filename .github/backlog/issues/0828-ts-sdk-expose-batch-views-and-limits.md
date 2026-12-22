---
title: "feat(sdk-ts): expose getTasks, getTasksRange, maxBatchSize, and maxPendingCredits on KeeperRegistryClient"
labels: [ts-sdk, enhancement, good-first-issue]
epic: E28
wave: 8
depends_on: []
---

## Summary

views.getTasksRange exists in packages/sdk-ts/src/methods/views.ts but is not exposed on KeeperRegistryClient, while getTasks, maxBatchSize, and maxPendingCredits are missing completely. Add all four view wrappers to src/methods/views.ts, expose them on KeeperRegistryClient, and export them from src/index.ts.

## Acceptance criteria

- [ ] KeeperRegistryClient exposes getTasks(taskIds), getTasksRange(from, count), maxBatchSize(), and maxPendingCredits().
- [ ] getTasks and getTasksRange decode Vec<Option<Task>> into (Task | undefined)[] using the shared toTask mapper.
- [ ] All four view helpers are exported from src/index.ts and covered by unit tests in test/views.test.ts.

## Files

- `packages/sdk-ts/src/methods/views.ts`
- `packages/sdk-ts/src/client.ts`
- `packages/sdk-ts/src/index.ts`
- `packages/sdk-ts/test/views.test.ts`
