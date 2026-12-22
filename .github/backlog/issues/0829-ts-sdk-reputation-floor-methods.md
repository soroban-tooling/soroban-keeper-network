---
title: "feat(sdk-ts): add setReputationFloor and reputationFloor methods to KeeperRegistryClient"
labels: [ts-sdk, enhancement, good-first-issue]
epic: E28
wave: 8
depends_on: []
---

## Summary

KeeperRegistryClient has no wrappers for the registry's set_reputation_floor admin entry point or reputation_floor view. Implement setReputationFloor in src/methods/admin.ts with local bounds validation (0..=10,000 bps throwing InvalidReputationFloor) and reputationFloor in src/methods/views.ts, exposing both on KeeperRegistryClient.

## Acceptance criteria

- [ ] setReputationFloor validates floorBps is an integer in 0..=10,000 locally and throws KeeperContractError(InvalidReputationFloor, { local: true }) otherwise.
- [ ] reputationFloor reads the contract's reputation_floor view and returns a number.
- [ ] Both methods are exposed on KeeperRegistryClient, exported from src/index.ts, and tested in test/admin.test.ts and test/views.test.ts.

## Files

- `packages/sdk-ts/src/methods/admin.ts`
- `packages/sdk-ts/src/methods/views.ts`
- `packages/sdk-ts/src/client.ts`
- `packages/sdk-ts/src/index.ts`
- `packages/sdk-ts/test/admin.test.ts`
