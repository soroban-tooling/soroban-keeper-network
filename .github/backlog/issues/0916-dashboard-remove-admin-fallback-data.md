---
title: "fix(dashboard): remove fabricated fallback parameters on AdminPage and show unconfigured state"
labels: [dashboard, bug, security, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

apps/dashboard/src/pages/Admin.tsx initializes state with hardcoded defaults (feeBps: 250, minReward: 10_000_000n, minStake: 50_000_000n, disputeWindow: 1_200, reputationFloor: 1_000) and swallows individual RPC or indexer errors via .catch() handlers. If mainnet contract IDs are missing or an RPC call fails, operators see plausible-looking fake parameters instead of an error. Remove fabricated fallback numbers and render explicit unconfigured or partial-read error states.

## Acceptance criteria

- [ ] AdminPage removes all hardcoded default parameter values and never masks failed RPC/indexer calls behind synthetic numbers.
- [ ] When registryContractId is unset or RPC fails, AdminPage renders a clear unconfigured/unavailable state for missing contract fields.
- [ ] Admin.test.tsx verifies RPC failure and missing contract ID render error/unconfigured notices rather than 250 bps or 1,200 ledgers.

## Files

- `apps/dashboard/src/pages/Admin.tsx`
- `apps/dashboard/src/pages/Admin.test.tsx`
