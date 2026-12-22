---
title: "perf(dashboard): debounce and filter TaskDetailPage live refetching by task ID"
labels: [dashboard, performance, enhancement, good-first-issue]
epic: E31
wave: 8
depends_on: [0919]
---

## Summary

apps/dashboard/src/pages/TaskDetail.tsx passes () => void load() directly to useLiveEvents, triggering full indexer taskDetail plus Soroban RPC getTask requests whenever any unrelated task event occurs anywhere on the network. Under mainnet throughput this causes excessive RPC load and UI jitter alongside the 1-second deadline countdown tick. Filter WebSocket callbacks by matching task_id and debounce concurrent refreshes.

## Acceptance criteria

- [ ] useLiveEvents or TaskDetailPage ignores WebSocket event notifications whose payload.task_id does not match the viewed task.
- [ ] Rapid back-to-back events for the same task are debounced so at most one refresh runs per burst.
- [ ] TaskDetail.test.tsx confirms unrelated task events do not trigger additional taskDetail or RPC fetches.

## Files

- `apps/dashboard/src/pages/TaskDetail.tsx`
- `apps/dashboard/src/hooks/useLiveEvents.ts`
- `apps/dashboard/src/pages/TaskDetail.test.tsx`
