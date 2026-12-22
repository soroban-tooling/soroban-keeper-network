---
title: "fix(dashboard): reset WebSocket cursor ref on network switch in useLiveEvents"
labels: [dashboard, bug, correctness, good-first-issue]
epic: E31
wave: 8
depends_on: []
---

## Summary

In apps/dashboard/src/hooks/useLiveEvents.ts, cursor is stored in a useRef across network changes, so switching between testnet and mainnet reconnects to the new indexer /stream endpoint with ?after=<stale_cursor> from the previous network. Depending on which network has higher event cursors, live streaming either skips events or replays invalid history. Reset cursor.current to undefined whenever network.indexerUrl changes.

## Acceptance criteria

- [ ] useLiveEvents clears cursor.current whenever network.indexerUrl changes before opening the new WebSocket connection.
- [ ] Closing an old WebSocket during cleanup does not trigger spurious reconnect timers for the previous network URL.
- [ ] Unit tests simulate switching from testnet to mainnet indexer URLs and verify the new WebSocket omits the prior network cursor.

## Files

- `apps/dashboard/src/hooks/useLiveEvents.ts`
- `apps/dashboard/src/config.tsx`
