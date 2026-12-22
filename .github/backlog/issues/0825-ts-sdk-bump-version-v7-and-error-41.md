---
title: "feat(sdk-ts): bump SUPPORTED_CONTRACT_VERSIONS.max to 7 and add TooManyPendingCredits error code"
labels: [ts-sdk, enhancement, correctness, good-first-issue]
epic: E28
wave: 8
depends_on: []
---

## Summary

contracts/keeper-registry/src/constants.rs bumped VERSION to 7 and added KeeperError::TooManyPendingCredits = 41, while packages/sdk-ts/src/constants.ts still caps SUPPORTED_CONTRACT_VERSIONS.max at 6 and packages/sdk-ts/src/errors.ts stops at ConditionNotMet = 40. Update both version constants and add TooManyPendingCredits = 41.

## Acceptance criteria

- [ ] SUPPORTED_CONTRACT_VERSIONS in packages/sdk-ts/src/constants.ts is updated to { min: 1, max: 7 } and COMPATIBLE_CONTRACT_VERSIONS in src/version.ts includes 7.
- [ ] KeeperErrorCode in packages/sdk-ts/src/errors.ts includes TooManyPendingCredits = 41.
- [ ] client.version() reports status: 'compatible' against a v7 registry without emitting mismatch warnings, and errors.test.ts verifies TooManyPendingCredits decoding.

## Files

- `packages/sdk-ts/src/constants.ts`
- `packages/sdk-ts/src/version.ts`
- `packages/sdk-ts/src/errors.ts`
- `packages/sdk-ts/src/errors.test.ts`
