---
title: "fix(indexer): scope ReorgDetector ledger fingerprints by contract_id for multi-contract ingestion"
labels: [indexer, bug, correctness, intermediate]
epic: E26
wave: 7
depends_on: [0742]
---

## Summary

Update ReorgDetector in indexer/src/reorg.rs and ledger_fingerprints schema so ledger hashes are scoped per contract_id rather than globally per ledger. Otherwise, polling Treasury or Governance events on the same ledger as KeeperRegistry triggers false LedgerDiscrepancyError panics.

## Acceptance criteria

- [ ] Key ledger_fingerprints primary key on (contract_id, ledger) in migration and ReorgDetector::observe
- [ ] Verify reorg detection still fires if any single contract's ledger events change on replay
- [ ] Add multi-contract test confirming simultaneous KeeperRegistry and Treasury events on the same ledger pass cleanly

## Files

- `indexer/src/reorg.rs`
- `indexer/migrations/0009_reorg_contract_scope.sql`
