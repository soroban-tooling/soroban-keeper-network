---
title: "docs(indexer): update INDEXER_API, INDEXER_SCHEMA, and INDEXER_DEPLOYMENT for v7 and Postgres"
labels: [docs, indexer, good-first-issue]
epic: E26
wave: 7
depends_on: [0756, 0760]
---

## Summary

Update docs/INDEXER_API.md, docs/INDEXER_SCHEMA.md, docs/INDEXER_DEPLOYMENT.md, and docs/INDEXER_SECURITY_REVIEW.md to document multi-contract indexing, v7 staking/dispute/verifier endpoints, trusted-proxy configuration, WAL backup procedures, and PostgreSQL deployment.

## Acceptance criteria

- [ ] Document all new environment variables, Postgres connection strings, and CLI binaries in docs/INDEXER_DEPLOYMENT.md
- [ ] Document new tables, indexes, and REST/WebSocket schemas in docs/INDEXER_SCHEMA.md and docs/INDEXER_API.md
- [ ] Update release gate checklist notes in docs/INDEXER_SECURITY_REVIEW.md

## Files

- `docs/INDEXER_API.md`
- `docs/INDEXER_SCHEMA.md`
- `docs/INDEXER_DEPLOYMENT.md`
- `docs/INDEXER_SECURITY_REVIEW.md`
