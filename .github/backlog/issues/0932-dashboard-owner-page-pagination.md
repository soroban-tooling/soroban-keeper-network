---
title: "fix(dashboard): paginate OwnerPage tasks beyond initial 100-task limit and compute accurate locked totals"
labels: [dashboard, bug, correctness, good-first-issue]
epic: E31
wave: 8
depends_on: []
---

## Summary

apps/dashboard/src/pages/Owner.tsx fetches only a single page via indexer.tasksByOwner(owner, undefined, 100) and computes totalLocked, status counts, and reward summaries solely from that truncated slice. Owners with more than 100 historical tasks receive silently undercounted locked escrow totals. Add cursor pagination controls and fetch full owner pages (with clear partial-load warnings if capped).

## Acceptance criteria

- [ ] OwnerPage supports cursor pagination across all tasks owned by the address instead of stopping at 100.
- [ ] Locked capital and status summary cards indicate whether totals cover all pages or are still loading additional pages.
- [ ] Owner.test.tsx verifies multi-page aggregation across nextCursor responses.

## Files

- `apps/dashboard/src/pages/Owner.tsx`
- `apps/dashboard/src/pages/Owner.test.tsx`
- `apps/dashboard/src/data/indexer.ts`
