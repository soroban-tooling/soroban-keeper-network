---
title: "fix(dashboard): decode ReputationRecord and effective_reputation to eliminate NaN display"
labels: [dashboard, ts-sdk, bug, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

contracts/keeper-registry/src/reputation.rs returns a ReputationRecord struct from keeper_reputation and effective_reputation, whereas packages/sdk-ts/src/methods/views.ts coerces the result with Number(result), yielding NaN in KeeperPage. Update the SDK view decoder and dashboard RegistryReader to parse ReputationRecord fields (score_bps, executions, failures, last_updated_ledger) and query effective_reputation for time-decayed accuracy. Render formatted basis points and execution stats on KeeperPage.

## Acceptance criteria

- [ ] SDK view helpers properly decode ReputationRecord fields and expose effectiveReputation alongside keeperReputation without producing NaN.
- [ ] KeeperPage displays formatted basis points percentage and raw execution counters instead of NaN.
- [ ] Unit tests in packages/sdk-ts/src/ and apps/dashboard/src/pages/Keeper.test.tsx assert decoded ReputationRecord rendering and untracked zero defaults.

## Files

- `packages/sdk-ts/src/methods/views.ts`
- `apps/dashboard/src/pages/Keeper.tsx`
- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/data/types.ts`
- `apps/dashboard/src/pages/Keeper.test.tsx`
