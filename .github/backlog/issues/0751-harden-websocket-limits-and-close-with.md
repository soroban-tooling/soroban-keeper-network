---
title: "security(indexer): finalize IDX-SEC-03 WebSocket connection caps and resolve dead close_with warning"
labels: [indexer, security, bug, intermediate]
epic: E26
wave: 7
depends_on: []
---

## Summary

Complete IDX-SEC-03 WebSocket hardening in indexer/src/api/websocket.rs by wiring or removing the dead close_with helper triggering compiler warnings, verifying per-IP/per-key concurrent socket caps and idle expiry, and exposing active WebSocket gauges on /metrics.

## Acceptance criteria

- [ ] Resolve the dead_code compiler warning on close_with in indexer/src/api/websocket.rs cleanly
- [ ] Expose active WebSocket connection and rejection counters in indexer/src/metrics.rs as required by the security review release gate
- [ ] Verify concurrent WebSocket upgrade tests enforce per-client and global limits and release permits on abrupt client disconnect

## Files

- `indexer/src/api/websocket.rs`
- `indexer/src/metrics.rs`
- `indexer/tests/websocket_fanout.rs`
