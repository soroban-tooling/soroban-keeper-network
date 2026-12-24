---
title: "feat(indexer): add online SQLite snapshot backup tool and admin command"
labels: [indexer, cli, tooling, intermediate]
epic: E26
wave: 7
depends_on: [0757]
---

## Summary

Provide an online SQLite backup helper and CLI subcommand in indexer/src/bin/backup.rs using SQLite VACUUM INTO so operators can take consistent point-in-time snapshots of a running WAL-mode indexer database without halting ingestion.

## Acceptance criteria

- [ ] Implement Store::backup_to(path) executing parameterized VACUUM INTO without blocking concurrent read queries
- [ ] Add indexer/src/bin/backup.rs CLI binary and document cron/snapshot usage
- [ ] Test verifies restored snapshot passes SQLite integrity_check and preserves checkpoints and events

## Files

- `indexer/src/store.rs`
- `indexer/src/bin/backup.rs`
- `indexer/Cargo.toml`
