---
title: "refactor(indexer): unify duplicate event.rs and events.rs modules into one canonical model"
labels: [indexer, correctness, intermediate]
epic: E26
wave: 7
depends_on: []
---

## Summary

Eliminate the split-brain between indexer/src/event.rs (used by alerts.rs and orphaned ingest/governance.rs) and indexer/src/events.rs (used by store.rs, parse.rs, and the API). Consolidate EventCursor, EventType, EventPayload, and IndexedEvent into one canonical module so alerts and multi-contract ingestion share live pipeline types.

## Acceptance criteria

- [ ] Remove duplicate type definitions in indexer/src/event.rs and migrate alerts.rs and all callers to canonical types in indexer/src/events.rs
- [ ] Preserve deterministic serialization format for stored payload JSON and REST/WebSocket wire responses
- [ ] Verify cargo test -p keeper-indexer passes with zero dead-code warnings across event types

## Files

- `indexer/src/event.rs`
- `indexer/src/events.rs`
- `indexer/src/lib.rs`
- `indexer/src/alerts.rs`
