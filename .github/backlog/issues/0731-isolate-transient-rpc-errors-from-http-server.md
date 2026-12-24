---
title: "fix(indexer): prevent transient RPC poll failures from crashing the HTTP API server"
labels: [indexer, bug, correctness, intermediate]
epic: E26
wave: 7
depends_on: [0729]
---

## Summary

Fix indexer/src/service.rs and indexer/src/backfill.rs where any transient error during steady-state polling exits Backfiller::run_until_shutdown, causing Service::run to abort the HTTP API server as well. Keep the API serving read queries and reporting unhealthy lag while ingestion retries with backoff, exiting only on fatal corruption such as LedgerDiscrepancyError.

## Acceptance criteria

- [ ] Catch transient EventSource errors in Backfiller::run_until_shutdown, log structured warnings, record lag metrics, and continue polling after backoff
- [ ] Continue escalating fatal errors (storage corruption or LedgerDiscrepancyError) so process supervision halts on inconsistent state
- [ ] Integration test proves /v1/health stays responsive (reporting lagging status) across simulated RPC outages

## Files

- `indexer/src/service.rs`
- `indexer/src/backfill.rs`
- `indexer/tests/service_process.rs`
