---
title: "feat(sdk-ts): expose updateVerifier and initialize methods on KeeperRegistryClient"
labels: [ts-sdk, enhancement, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

KeeperRegistryClient currently lacks typed wrappers for update_verifier (allowing task owners to attach or clear a verifier contract on Pending tasks) and initialize (configuring admin, reward token, and fee_bps). Add updateVerifier and initialize methods, expose them on KeeperRegistryClient, and export them from src/index.ts.

## Acceptance criteria

- [ ] updateVerifier({ owner, taskId, verifier?, signer? }) invokes update_verifier with addressArg(owner), u64Arg(taskId), and optionalAddressArg(verifier).
- [ ] initialize({ admin, rewardToken, feeBps, signer? }) validates feeBps in 0..=10,000 locally and invokes initialize.
- [ ] Unit tests cover attaching/clearing verifiers and initializing with valid and invalid parameters.

## Files

- `packages/sdk-ts/src/methods/updateVerifier.ts`
- `packages/sdk-ts/src/methods/admin.ts`
- `packages/sdk-ts/src/client.ts`
- `packages/sdk-ts/src/index.ts`
