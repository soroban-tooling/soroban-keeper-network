---
title: "feat(indexer): detect Soroban RPC pruned-ledger gaps beyond 24h retention and surface recovery alerts"
labels: [indexer, correctness, observability, advanced]
epic: E26
wave: 7
depends_on: [0726, 0731]
---

## Summary

Handle Soroban RPC's ~24-hour ledger retention limit in indexer/src/rpc.rs and backfill.rs when an indexer starts or resumes behind the RPC's oldest available ledger. Parse RPC out-of-range/pruned errors, record a ledger-gap event/metric, and support an explicit operator recovery mode or archive-RPC fallback instead of looping infinitely.

## Acceptance criteria

- [ ] Detect Soroban RPC ledger-pruned errors and expose oldest_available_ledger metadata from getHealth/error responses
- [ ] Increment a dedicated pruned-gap counter, mark health status degraded with explicit gap range, and optionally invoke configured archive EventSource
- [ ] Tests cover gap detection, metric increment, and explicit --allow-pruned-skip or archive-source recovery

## Files

- `indexer/src/rpc.rs`
- `indexer/src/backfill.rs`
- `indexer/src/progress.rs`
- `indexer/src/metrics.rs`
