---
title: "fix(dashboard): remove hardcoded demo recipients on TreasuryPage when contract is unassigned"
labels: [dashboard, bug, security, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

In apps/dashboard/src/pages/Treasury.tsx, when network.treasuryContractId is empty or invalid, the else branch injects two fabricated recipient addresses with 60% and 40% shares as demonstration data. Showing synthetic recipient addresses on a live mainnet operations dashboard risks operators mistaking placeholder accounts for active protocol recipients. Remove the demo branch and render an explicit unconfigured-contract notice and EmptyState.

## Acceptance criteria

- [ ] TreasuryPage no longer renders synthetic CAAAA.../CBBBB... 60%/40% recipient rows when treasuryContractId is missing or invalid.
- [ ] When treasuryContractId is unconfigured, TreasuryPage displays an explicit configuration-required alert and zero recipient rows.
- [ ] Treasury.test.tsx tests both configured TreasuryClient responses and the unconfigured contract state.

## Files

- `apps/dashboard/src/pages/Treasury.tsx`
- `apps/dashboard/src/pages/Treasury.test.tsx`
