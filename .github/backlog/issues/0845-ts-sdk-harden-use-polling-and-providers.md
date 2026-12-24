---
title: "feat(sdk-ts): prevent overlapping usePolling requests and add Governance and Treasury React providers"
labels: [ts-sdk, dashboard, enhancement, intermediate]
epic: E28
wave: 8
depends_on: [0820, 0837, 0843]
---

## Summary

usePolling in packages/sdk-ts/src/react/usePolling.ts can trigger overlapping refetch calls on slow RPCs and does not expose provider contexts for GovernanceClient or TreasuryClient. Add in-flight request deduplication/cancellation in usePolling and optional GovernanceProvider / TreasuryProvider hooks in src/react/.

## Acceptance criteria

- [ ] usePolling skips or supersedes overlapping interval ticks while a fetch is still in-flight and resets intervals cleanly when pollIntervalMs changes.
- [ ] GovernanceProvider / useGovernanceClient and TreasuryProvider / useTreasuryClient are exported from src/react/index.ts.
- [ ] Unit tests cover rapid pollIntervalMs updates, hidden-tab pause/resume, and missing-provider error messages.

## Files

- `packages/sdk-ts/src/react/usePolling.ts`
- `packages/sdk-ts/src/react/provider.tsx`
- `packages/sdk-ts/src/react/index.ts`
