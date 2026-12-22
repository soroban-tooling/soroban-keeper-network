---
title: "fix(indexer): configure connect and request timeouts on WebhookTransport HTTP client"
labels: [indexer, bug, observability, good-first-issue]
epic: E26
wave: 7
depends_on: []
---

## Summary

Fix WebhookTransport::new in indexer/src/alerts.rs which builds a bare reqwest::Client::new() with no timeout. A hung or blackholed webhook receiver can stall alert dispatch tasks indefinitely without bounded connect and request timeouts.

## Acceptance criteria

- [ ] Configure explicit connect_timeout and request timeout (e.g. 5s connect, 10s total) in WebhookTransport::new
- [ ] Return AlertError::Transport cleanly on timeout without panicking or blocking caller tasks
- [ ] Add unit test against a stalled local TCP listener confirming WebhookTransport times out within expected bounds

## Files

- `indexer/src/alerts.rs`
- `indexer/tests/alerts.rs`
