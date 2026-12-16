---
title: "fix(dashboard): fetch latest treasury distribution events newest-first instead of oldest-first"
labels: [dashboard, bug, correctness, good-first-issue]
epic: E31
wave: 8
depends_on: []
---

## Summary

apps/dashboard/src/pages/Treasury.tsx calls indexer.events(undefined, 100) without an event_type filter or descending order, returning only the first 100 events from genesis and filtering client-side for distribution/fees_swept events. On any active deployment with more than 100 task events, recent treasury sweeps vanish from the table completely. Query treasury/sweep event types explicitly in newest-first order with pagination.

## Acceptance criteria

- [ ] TreasuryPage requests filtered treasury/fee-sweep events ordered newest-first rather than scanning the oldest 100 global events.
- [ ] Recent fees_swept and distributed events appear at the top of the distribution history table even when thousands of task events exist.
- [ ] Treasury.test.tsx covers pagination and ordering of distribution history rows.

## Files

- `apps/dashboard/src/pages/Treasury.tsx`
- `apps/dashboard/src/data/indexer.ts`
- `apps/dashboard/src/pages/Treasury.test.tsx`
