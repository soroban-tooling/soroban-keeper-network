---
title: "feat(indexer): add contract_id scoping and multi-contract event ingestion routing"
labels: [indexer, enhancement, advanced]
epic: E26
wave: 7
depends_on: [0734]
---

## Summary

Extend indexer/src/config.rs, store.rs, and backfill.rs to ingest multiple Soroban contracts simultaneously (KeeperRegistry, Treasury, and Governance) instead of a single contract_id. Add contract_id and contract_kind columns with per-contract checkpoints so shared topic pairs like (init, admin) and (paused, admin) never collide across contracts.

## Acceptance criteria

- [ ] Add optional INDEXER_TREASURY_CONTRACT_ID and INDEXER_GOVERNANCE_CONTRACT_ID settings in Config alongside INDEXER_CONTRACT_ID
- [ ] Add migration adding contract_id column to events and per-contract checkpoint tracking in Store
- [ ] Route raw event parsing by source contract_id in Backfiller and parse_event so shared admin topics decode cleanly per contract

## Files

- `indexer/migrations/0006_multi_contract.sql`
- `indexer/src/config.rs`
- `indexer/src/backfill.rs`
- `indexer/src/store.rs`
- `indexer/src/ingest/parse.rs`
