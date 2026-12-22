---
title: "feat(indexer): wire AlertManager evaluation into Ingestor and Service runtime"
labels: [indexer, observability, enhancement, intermediate]
epic: E26
wave: 7
depends_on: [0734, 0745]
---

## Summary

Connect the existing AlertManager in indexer/src/alerts.rs into Ingestor::ingest_batch and Service::new so high-signal registry and governance events actually dispatch alerts at runtime. Currently alerts.rs is only exercised in unit tests and never instantiated by main.rs or Service.

## Acceptance criteria

- [ ] Add optional INDEXER_ALERT_WEBHOOK_URL and alert rule config fields in indexer/src/config.rs
- [ ] Invoke AlertManager::process_event for newly stored events (excluding duplicates) inside Ingestor::ingest_batch without blocking ingestion on webhook errors
- [ ] Add integration test proving a freshly ingested Paused, AdminTransferred, or ProposalCreated event triggers AlertTransport::send

## Files

- `indexer/src/alerts.rs`
- `indexer/src/ingest/mod.rs`
- `indexer/src/service.rs`
- `indexer/src/config.rs`
