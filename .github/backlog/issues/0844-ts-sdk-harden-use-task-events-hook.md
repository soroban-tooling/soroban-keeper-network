---
title: "fix(sdk-ts): fix stale eventTypes filter and async unmount races in useTaskEvents"
labels: [ts-sdk, bug, dashboard, intermediate]
epic: E28
wave: 8
depends_on: [0834]
---

## Summary

useTaskEvents in packages/sdk-ts/src/react/useTaskEvents.ts omits eventTypes from its useCallback dependency array (causing stale filters), updates React state after unmount if an in-flight getEvents resolves post-cleanup, and grows the events array unboundedly. Track eventTypes via ref, guard state updates against unmount cancellation, and add an optional maxEvents cap.

## Acceptance criteria

- [ ] Updated eventTypes prop changes take effect immediately on the next poll via a ref without resetting the ledger cursor.
- [ ] Unmounting while getLatestLedger or getEvents is in-flight prevents setEvents, setError, or setLoading calls.
- [ ] Optional maxEvents option bounds memory growth while preserving seenEventIds deduplication.
- [ ] Tests in src/react/useTaskEvents.test.ts verify unmount safety, dynamic eventTypes changes, and buffer capping.

## Files

- `packages/sdk-ts/src/react/useTaskEvents.ts`
- `packages/sdk-ts/src/react/useTaskEvents.test.ts`
