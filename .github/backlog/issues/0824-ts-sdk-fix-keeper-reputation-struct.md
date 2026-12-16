---
title: "fix(sdk-ts): decode ReputationRecord struct in keeperReputation and add effectiveReputation"
labels: [ts-sdk, bug, correctness, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

views.keeperReputation in packages/sdk-ts/src/methods/views.ts runs Number(result) on the contract's ReputationRecord struct ({ successes, missed_claims, score_bps, last_updated_ledger }), producing NaN at runtime. Decode the full camelCase ReputationRecord type in keeperReputation and expose effectiveReputation on KeeperRegistryClient.

## Acceptance criteria

- [ ] ReputationRecord interface ({ successes: bigint; missedClaims: bigint; scoreBps: number; lastUpdatedLedger: number }) is defined in src/types.ts and exported from src/index.ts.
- [ ] views.keeperReputation decodes the contract struct cleanly without returning NaN (defaulting to a zeroed record when null/undefined).
- [ ] views.effectiveReputation and KeeperRegistryClient.effectiveReputation query the contract's effective_reputation view and return ReputationRecord.
- [ ] Unit tests in packages/sdk-ts/test/views.test.ts verify ReputationRecord decoding for untracked and active keepers.

## Files

- `packages/sdk-ts/src/methods/views.ts`
- `packages/sdk-ts/src/client.ts`
- `packages/sdk-ts/src/types.ts`
- `packages/sdk-ts/src/index.ts`
- `packages/sdk-ts/test/views.test.ts`
