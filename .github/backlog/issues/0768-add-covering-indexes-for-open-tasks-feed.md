---
title: "perf(indexer): add covering composite indexes for open-tasks feed and keeper activity queries"
labels: [indexer, performance, good-first-issue]
epic: E26
wave: 7
depends_on: [0740]
---

## Summary

Add composite SQLite and PostgreSQL indexes on (event_type, task_id, cursor) and (keeper_address, event_type, cursor) to speed up open-tasks feed folds and keeper history pagination as event volume scales on mainnet.

## Acceptance criteria

- [ ] Add covering index migration in both SQLite migrations/ and PostgreSQL migrations_pg/
- [ ] Verify EXPLAIN QUERY PLAN in tests confirms index usage for events_after and open_tasks_by_feed queries

## Files

- `indexer/migrations/0010_covering_indexes.sql`
- `indexer/migrations_pg/0002_covering_indexes.sql`
- `indexer/src/store.rs`
