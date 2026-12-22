---
title: "feat(indexer): generalize Store pool and queries to support PostgreSQL alongside SQLite"
labels: [indexer, performance, enhancement, advanced]
epic: E26
wave: 7
depends_on: [0740, 0742]
---

## Summary

Enable horizontal scaling and high-concurrency mainnet deployments by adding a PostgreSQL backend option to indexer/src/store.rs alongside SQLite. Dispatch on INDEXER_DATABASE_URL scheme (sqlite:// vs postgres://) while keeping a unified Store API for Ingestor, Backfiller, and REST handlers.

## Acceptance criteria

- [ ] Enable sqlx postgres feature in indexer/Cargo.toml and abstract dialect-specific SQL bindings in Store and ApiKeys
- [ ] Ensure existing sqlite::memory: unit tests continue passing with zero behavioral regressions
- [ ] Add conditional Postgres integration test suite verifying insert_event idempotency and cursor pagination

## Files

- `indexer/Cargo.toml`
- `indexer/src/store.rs`
- `indexer/src/api/auth.rs`
- `indexer/src/reorg.rs`
