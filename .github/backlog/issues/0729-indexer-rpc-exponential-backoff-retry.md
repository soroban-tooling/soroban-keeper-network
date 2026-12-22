---
title: "feat(indexer): add exponential backoff retry with jitter for transient Soroban RPC errors"
labels: [indexer, enhancement, observability, intermediate]
epic: E26
wave: 7
depends_on: []
---

## Summary

Add configurable retry-with-backoff in indexer/src/rpc.rs for transient HTTP 429/5xx, timeout, and connection failures when calling getHealth, getEvents, and getLatestLedger. Currently a single transient network blip immediately fails the call.

## Acceptance criteria

- [ ] Retry transient transport, HTTP 429, and 5xx RPC errors with bounded exponential backoff and jitter while failing fast on permanent 4xx JSON-RPC errors
- [ ] Expose retry attempt and RPC error metrics in indexer/src/metrics.rs
- [ ] Unit tests verify retry count, backoff cap, and immediate propagation of non-retryable decoding errors

## Files

- `indexer/src/rpc.rs`
- `indexer/src/config.rs`
- `indexer/src/metrics.rs`
