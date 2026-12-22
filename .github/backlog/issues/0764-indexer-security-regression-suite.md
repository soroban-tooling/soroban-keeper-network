---
title: "test(indexer): add security regression tests for CORS, trusted proxies, and alert dedup"
labels: [indexer, security, testing, intermediate]
epic: E26
wave: 7
depends_on: [0748, 0752, 0753]
---

## Summary

Add integration tests covering every new security hardening control: trusted vs untrusted X-Forwarded-For extraction, CORS origin enforcement, persistent alert deduplication across restarts, and CLI-issued/revoked API key enforcement.

## Acceptance criteria

- [ ] Verify spoofed X-Forwarded-For headers from untrusted peers cannot bypass IP rate limits
- [ ] Verify revoked API keys are rejected immediately with 401 on the very next HTTP or WebSocket request
- [ ] All security regression tests pass under cargo test -p keeper-indexer

## Files

- `indexer/tests/service_process.rs`
- `indexer/tests/websocket_fanout.rs`
- `indexer/tests/alerts.rs`
