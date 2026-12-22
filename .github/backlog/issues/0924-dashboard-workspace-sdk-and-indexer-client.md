---
title: "refactor(dashboard): replace relative SDK imports and duplicate indexer client with workspace packages"
labels: [dashboard, ts-sdk, tooling, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

apps/dashboard/src/wallet/WalletProvider.tsx and Treasury.tsx import directly from ../../../../packages/sdk-ts/src/..., bypassing package boundaries and build outputs, while apps/dashboard/src/data/indexer.ts maintains a duplicate DashboardIndexer HTTP client alongside packages/indexer-client. Declare @soroban-keeper-network/sdk and @soroban-keeper-network/indexer-client in apps/dashboard/package.json and migrate all imports to their public package entrypoints. Remove redundant hand-rolled fetch wrappers.

## Acceptance criteria

- [ ] Zero relative imports reaching into ../../../../packages/ exist in apps/dashboard/src/.
- [ ] apps/dashboard/package.json depends on @soroban-keeper-network/sdk and @soroban-keeper-network/indexer-client, and DashboardIndexer delegates to IndexerClient.
- [ ] npm run build, npm test, and .github/workflows/dashboard-deploy.yml build both upstream packages cleanly before bundling the dashboard.

## Files

- `apps/dashboard/package.json`
- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/pages/Treasury.tsx`
- `apps/dashboard/src/data/indexer.ts`
- `.github/workflows/dashboard-deploy.yml`
