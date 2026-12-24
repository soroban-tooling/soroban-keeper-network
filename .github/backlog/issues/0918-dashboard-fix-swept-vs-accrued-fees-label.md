---
title: "fix(dashboard): distinguish total_fees_swept from accrued registry fees in Treasury and Stats"
labels: [dashboard, bug, correctness, good-first-issue]
epic: E31
wave: 8
depends_on: [0917]
---

## Summary

Both apps/dashboard/src/pages/Treasury.tsx and apps/dashboard/src/pages/Stats.tsx fall back to indexer.adminConfig().total_fees_swept when registry RPC is unavailable and label that figure as Accrued fees awaiting sweep or fees accrued. Because total_fees_swept tracks cumulative historical sweeps while feesAccrued tracks unswept registry fees, this misleads operators during RPC fallback. Display swept fees and unswept accrued fees as separate clearly labeled values.

## Acceptance criteria

- [ ] TreasuryPage and StatsPage never display total_fees_swept under an Accrued fees or Pending distribution heading.
- [ ] When live RPC feesAccrued is unavailable, both pages show Accrued fees unavailable (RPC required) alongside the separate Indexed lifetime swept fees metric.
- [ ] Treasury.test.tsx and Stats.test.tsx assert distinct labels and values for swept vs accrued fees.

## Files

- `apps/dashboard/src/pages/Treasury.tsx`
- `apps/dashboard/src/pages/Stats.tsx`
- `apps/dashboard/src/data/indexer.ts`
- `apps/dashboard/src/pages/Treasury.test.tsx`
- `apps/dashboard/src/pages/Stats.test.tsx`
