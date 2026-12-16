---
title: "ops(backup): test indexer database backup and restore with measured RPO/RTO"
labels: [indexer, observability, testing, intermediate]
epic: E35
wave: 10
depends_on: [1026]
---

## Summary

docs/MAINNET_READINESS.md requires a dated backup and restore report with measured Recovery Point Objective and Recovery Time Objective for indexer state. Perform a live SQLite backup while the testnet indexer ingests events, restore onto a clean volume, and verify event parity.

## Acceptance criteria

- [ ] Online backup and cold restore into a fresh indexer container complete without SQLite corruption or migration mismatch
- [ ] Restored indexer catches up cleanly from the backed-up cursor with zero missing or duplicate events
- [ ] Dated restore report in docs/INDEXER_DEPLOYMENT.md records exact measured RPO and RTO values

## Files

- `docs/INDEXER_DEPLOYMENT.md`
- `indexer/src/store.rs`
- `ops/docker-compose.yml`
