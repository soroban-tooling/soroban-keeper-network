---
title: "fix(indexer): replace orphaned non-compiling ingest/governance.rs and governance.sql with sqlx store integration"
labels: [indexer, bug, correctness, advanced]
epic: E26
wave: 7
depends_on: [0734, 0742]
---

## Summary

Fix indexer/src/ingest/governance.rs and indexer/src/schema/governance.sql, which are not wired into indexer/src/ingest/mod.rs and fail to compile because they reference non-existent tokio_postgres, crate::numeric, and crate::IndexerError symbols. Port governance storage and schema to sqlx migrations and the Store architecture.

## Acceptance criteria

- [ ] Move governance tables from orphaned indexer/src/schema/governance.sql into numbered sqlx migrations
- [ ] Rewrite indexer/src/ingest/governance.rs using sqlx and canonical crate::events types, and declare pub mod governance in indexer/src/ingest/mod.rs
- [ ] Verify cargo check --all-targets compiles cleanly with governance module enabled

## Files

- `indexer/src/ingest/governance.rs`
- `indexer/src/ingest/mod.rs`
- `indexer/src/schema/governance.sql`
- `indexer/migrations/0007_governance.sql`
