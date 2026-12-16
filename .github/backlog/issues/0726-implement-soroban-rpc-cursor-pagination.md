---
title: "fix(indexer): deserialize and loop Soroban RPC getEvents cursor until page exhaustion"
labels: [indexer, bug, correctness, advanced]
epic: E26
wave: 7
depends_on: []
---

## Summary

Fix silent permanent event loss in indexer/src/rpc.rs where RawEventsPage ignores the Soroban RPC cursor field and HttpClient::get_events only issues a single page request. Deserialize the cursor string from getEvents responses and paginate via pagination.cursor until no cursor or fewer than limit events remain.

## Acceptance criteria

- [ ] Add Option<String> cursor to RawEventsPage and EventPage in indexer/src/rpc.rs
- [ ] Update EventSource::get_events or introduce cursor-aware pagination loop in HttpClient to pass pagination: { cursor, limit } on subsequent calls
- [ ] Verify multi-page getEvents fixtures return every event across cursor pages without drops or duplicates

## Files

- `indexer/src/rpc.rs`
- `indexer/src/backfill.rs`
