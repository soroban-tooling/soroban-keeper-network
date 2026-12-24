---
title: "docs(mainnet): update docs/INDEXER_DEPLOYMENT.md with mainnet backfill and security"
labels: [docs, indexer, observability, intermediate]
epic: E37
wave: 10
depends_on: [1020, 1044, 1073]
---

## Summary

Update docs/INDEXER_DEPLOYMENT.md, docs/INDEXER_API.md, and docs/INDEXER_SCHEMA.md with mainnet deployment parameters learned during the soak test and backup drills. Document mainnet start-ledger backfill flags, API-key management, reverse-proxy WebSocket limits, and verified SQLite restore steps.

## Acceptance criteria

- [ ] docs/INDEXER_DEPLOYMENT.md records tested mainnet backup/restore procedures with RPO/RTO benchmarks and proxy limit headers
- [ ] scripts/docs/generate-indexer-api.mjs regenerates docs/INDEXER_API.md cleanly from indexer/openapi.yaml
- [ ] All documented environment variables and migration files match indexer/src/config.rs and indexer/migrations/

## Files

- `docs/INDEXER_DEPLOYMENT.md`
- `docs/INDEXER_API.md`
- `docs/INDEXER_SCHEMA.md`
- `scripts/docs/generate-indexer-api.mjs`
