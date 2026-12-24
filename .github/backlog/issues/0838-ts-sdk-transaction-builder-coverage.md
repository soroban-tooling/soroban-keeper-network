---
title: "feat(sdk-ts): extend transactionBuilder unsigned XDR helpers for staking, admin, and governance calls"
labels: [ts-sdk, enhancement, security, intermediate]
epic: E28
wave: 8
depends_on: [0820, 0827]
---

## Summary

packages/sdk-ts/src/transactionBuilder.ts provides unsigned transaction XDR builders for wallet/multisig signing flows, but covers only core task entry points. Extend unsigned XDR building and signed XDR submission helpers to support batchRegisterTasks, staking operations, admin updates, and governance proposals.

## Acceptance criteria

- [ ] Unsigned XDR builder helpers support batchRegisterTasks, stakeDeposit, initiateUnbond, withdrawStake, and GovernanceClient proposal/vote calls.
- [ ] All helpers validate source public key format and contract bounds locally before calling simulateTransaction.
- [ ] Tests in src/transactionBuilder.test.ts verify assembled unsigned XDR round-trips cleanly.

## Files

- `packages/sdk-ts/src/transactionBuilder.ts`
- `packages/sdk-ts/src/transactionBuilder.test.ts`
- `packages/sdk-ts/src/index.ts`
