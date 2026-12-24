---
title: "fix(sdk-ts): add retry logic and signer.publicKey === source validation to TreasuryClient"
labels: [ts-sdk, bug, security, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

TreasuryClient in packages/sdk-ts/src/treasury/client.ts does not verify signer.publicKey === source in resolveSigner and does not wrap sendTransaction/getTransaction with withRetry, unlike KeeperRegistryClient. Add signer-source equality enforcement and transient RPC retry handling using decodeTreasuryErrorCode as the permanent-error check.

## Acceptance criteria

- [ ] TreasuryClient.resolveSigner throws TreasurySdkError locally when signer.publicKey !== source.
- [ ] TreasuryClientOptions supports maxRetries and retryBaseMs, and sendTransaction/getTransaction retry transient RPC failures while immediately surfacing TreasuryContractError.
- [ ] Unit tests in test/treasury.test.ts verify mismatched signer rejection and transient retry behavior.

## Files

- `packages/sdk-ts/src/treasury/client.ts`
- `packages/sdk-ts/test/treasury.test.ts`
