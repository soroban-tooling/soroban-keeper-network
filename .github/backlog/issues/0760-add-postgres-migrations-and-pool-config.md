---
title: "feat(indexer): add PostgreSQL schema migrations and connection pool tuning options"
labels: [indexer, performance, tooling, intermediate]
epic: E26
wave: 7
depends_on: [0759]
---

## Summary

Create PostgreSQL-compatible SQL migrations under indexer/migrations_pg/ matching every table and index in the SQLite schema, and expose INDEXER_DB_MAX_CONNECTIONS and acquire timeouts in indexer/src/config.rs.

## Acceptance criteria

- [ ] Author indexer/migrations_pg/ scripts using BIGSERIAL cursors, TIMESTAMPTZ/BIGINT types, and covering indexes
- [ ] Expose configurable pool max_connections and acquire_timeout_secs in Config
- [ ] Update indexer/src/bin/migrate.rs to detect database URL dialect and apply the matching migration directory

## Files

- `indexer/migrations_pg/0001_initial.sql`
- `indexer/src/bin/migrate.rs`
- `indexer/src/config.rs`
- `indexer/src/store.rs`
