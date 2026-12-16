---
title: "fix(dashboard): remove 5,000-event ceiling in StatsPage and use aggregated indexer stats"
labels: [dashboard, indexer, bug, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

apps/dashboard/src/pages/Stats.tsx paginates /events in chunks of 500 up to collected.length < 5,000 and aggregates daily counts in the browser. Once mainnet exceeds five thousand events, StatsPage silently freezes on the oldest five thousand records and misreports active keepers, total executions, and 14-day charts. Replace the client-side event scan with a dedicated server-side stats summary or descending time-bounded query plus truncation disclosure.

## Acceptance criteria

- [ ] StatsPage no longer stops silently at 5,000 oldest events when rendering protocol totals and 14-day charts.
- [ ] Daily volume and execution totals reflect current network activity accurately without downloading unbounded raw event logs in the browser.
- [ ] Stats.test.tsx verifies large-history handling and clear status messaging when historical windows are bounded.

## Files

- `apps/dashboard/src/pages/Stats.tsx`
- `apps/dashboard/src/data/indexer.ts`
- `apps/dashboard/src/pages/Stats.test.tsx`
