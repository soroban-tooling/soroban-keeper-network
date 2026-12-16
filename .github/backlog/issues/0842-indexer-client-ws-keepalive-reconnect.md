---
title: "feat(indexer-client): add WebSocket keepalive ping and auto-reconnect with cursor resume"
labels: [indexer, ts-sdk, enhancement, advanced]
epic: E28
wave: 8
depends_on: [0840]
---

## Summary

indexer/src/api/websocket.rs closes idle WebSocket connections after IDLE_TIMEOUT (60s), yet subscribeToEvents in packages/indexer-client/src/websocket.ts neither sends keepalive pings nor reconnects on unexpected socket drops. Add periodic keepalive pings under 60s and opt-in bounded exponential-backoff reconnect that resumes from the last observed event cursor.

## Acceptance criteria

- [ ] subscribeToEvents sends periodic keepalive ping/heartbeat frames at a configurable interval (default 30s, strictly under IDLE_TIMEOUT) when supported by the socket.
- [ ] When autoReconnect is enabled, non-manual socket closures trigger exponential-backoff reconnection with after set to the latest observed IndexedEvent.cursor.
- [ ] Calling subscription.close() cancels pending reconnect timers and heartbeat intervals cleanly.
- [ ] Tests in websocket.test.ts verify heartbeat scheduling, cursor-preserving reconnect, and clean shutdown.

## Files

- `packages/indexer-client/src/websocket.ts`
- `packages/indexer-client/src/types.ts`
- `packages/indexer-client/src/websocket.test.ts`
