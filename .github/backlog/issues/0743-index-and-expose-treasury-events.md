---
title: "feat(indexer): index Treasury contract events and expose treasury distribution endpoints"
labels: [indexer, enhancement, intermediate]
epic: E26
wave: 7
depends_on: [0742]
---

## Summary

Add decoding, storage, and REST endpoints for every event emitted in contracts/treasury/src/events.rs (radd, rrm, rshr, dist/recip, dist/total, wdraw/recip, and admin lifecycle). Expose treasury recipient shares, historical distributions, and claimable balances under /v1/treasury.

## Acceptance criteria

- [ ] Parse all Treasury contract events including Vec<(Address, i128)> breakdown decoding in rpc.rs and parse.rs
- [ ] Fold current recipient shares, total distributed, and withdrawn balances in indexer/src/state.rs
- [ ] Expose GET /v1/treasury/summary and GET /v1/treasury/distributions with bounded cursor pagination

## Files

- `indexer/src/rpc.rs`
- `indexer/src/events.rs`
- `indexer/src/ingest/parse.rs`
- `indexer/src/api/rest.rs`
- `indexer/src/api/types.rs`
