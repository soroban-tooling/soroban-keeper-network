---
title: "fix(indexer): persist AlertManager incident dedup state in DB instead of unbounded HashSet"
labels: [indexer, bug, performance, intermediate]
epic: E26
wave: 7
depends_on: [0746]
---

## Summary

Replace the unbounded in-memory HashSet inside AlertManager (indexer/src/alerts.rs) with database-backed persistence in Store so incident deduplication survives process restarts and does not grow memory without bound over long uptime.

## Acceptance criteria

- [ ] Add alert_incidents table via migration recording incident key, rule_id, and dispatched_at with INSERT ... ON CONFLICT DO NOTHING
- [ ] Update AlertManager to check and record incidents atomically via Store while keeping an in-memory fallback constructor for unit tests
- [ ] Verify restarting the indexer and replaying historical ledgers never duplicates already-sent alerts

## Files

- `indexer/src/alerts.rs`
- `indexer/src/store.rs`
- `indexer/migrations/0008_alert_incidents.sql`
