---
title: "feat(indexer): add operator CLI binary for API key issue, revoke, and list"
labels: [indexer, cli, security, intermediate]
epic: E26
wave: 7
depends_on: []
---

## Summary

Add an operator CLI binary in indexer/src/bin/api-keys.rs wrapping ApiKeys::issue, revoke, and list from indexer/src/api/auth.rs. Currently API key management functions exist only as library calls with no executable CLI entry point for operators.

## Acceptance criteria

- [ ] Create indexer/src/bin/api-keys.rs supporting subcommands issue --label --rate-limit, revoke --key-id, and list against INDEXER_DATABASE_URL
- [ ] Print plaintext secret once on issue and never log or display stored hashes
- [ ] Add integration test exercising CLI issue, list, and revoke against a temporary SQLite store

## Files

- `indexer/src/bin/api-keys.rs`
- `indexer/src/api/auth.rs`
- `indexer/Cargo.toml`
