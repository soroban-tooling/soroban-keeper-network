---
title: "fix(sdk-ts): add retry logic and signer.publicKey === source validation to GovernanceClient"
labels: [ts-sdk, bug, security, intermediate]
epic: E28
wave: 8
depends_on: [0817]
---

## Summary

Unlike KeeperRegistryClient, GovernanceClient in packages/sdk-ts/src/governance/client.ts does not validate that signer.publicKey matches the transaction source address in resolveSigner, and calls sendTransaction/getTransaction without retry handling. Add source-signer parity validation and withRetry backoff on transient RPC failures while skipping retries on decodable GovernanceErrorCode rejections.

## Acceptance criteria

- [ ] GovernanceClient.resolveSigner throws GovernanceSdkError immediately if signer.publicKey !== source.
- [ ] GovernanceClientOptions accepts maxRetries and retryBaseMs, and sendTransaction/getTransaction use withRetry with decodeGovernanceErrorCode as permanent-error predicate.
- [ ] Tests verify mismatched signer fails without RPC calls and transient 503s retry while GovernanceContractError fails fast.

## Files

- `packages/sdk-ts/src/governance/client.ts`
- `packages/sdk-ts/test/governance.test.ts`
