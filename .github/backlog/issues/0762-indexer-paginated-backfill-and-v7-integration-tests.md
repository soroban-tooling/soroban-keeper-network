---
title: "test(indexer): add end-to-end tests for paginated backfill, reorgs, and v7 state folds"
labels: [indexer, testing, correctness, intermediate]
epic: E26
wave: 7
depends_on: [0728, 0740]
---

## Summary

Add end-to-end integration tests exercising multi-page cursor backfill, mid-page failure resumption, reorg detection across pages, and v7 staking/dispute/verifier state folding in indexer/tests/.

## Acceptance criteria

- [ ] Test resuming an interrupted multi-page backfill yields exact event counts and zero duplicates
- [ ] Test LedgerDiscrepancyError triggers before corrupting stored state when a contradicted ledger reappears across cursor pages
- [ ] Verify folded keeper stakes, slashes, disputes, and task verifiers match expected values

## Files

- `indexer/tests/idempotency.rs`
- `indexer/tests/queries.rs`
