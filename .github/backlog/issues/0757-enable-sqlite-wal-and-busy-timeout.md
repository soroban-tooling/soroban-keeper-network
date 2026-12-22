---
title: "perf(indexer): enable SQLite WAL journal mode and busy_timeout on Store::connect"
labels: [indexer, performance, bug, good-first-issue]
epic: E26
wave: 7
depends_on: []
---

## Summary

Configure SQLite journal_mode=WAL, synchronous=NORMAL, foreign_keys=ON, and a 5-second busy_timeout on SqliteConnectOptions inside Store::connect (indexer/src/store.rs). Without WAL mode and busy_timeout, concurrent ingestion writes and REST/WebSocket reads contend on database locks and return SQLITE_BUSY errors under load.

## Acceptance criteria

- [ ] Set SqliteJournalMode::Wal, SqliteSynchronous::Normal, foreign_keys(true), and busy_timeout(Duration::from_secs(5)) in Store::connect
- [ ] Add test spawning concurrent writer and reader tasks against a file-backed SQLite DB to verify zero SQLITE_BUSY failures

## Files

- `indexer/src/store.rs`
- `indexer/tests/queries.rs`
