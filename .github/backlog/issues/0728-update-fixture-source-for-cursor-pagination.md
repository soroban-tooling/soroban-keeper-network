---
title: "test(indexer): update FixtureSource to simulate Soroban RPC cursor pagination and truncation"
labels: [indexer, testing, correctness, intermediate]
epic: E26
wave: 7
depends_on: [0726, 0727]
---

## Summary

Update FixtureSource in indexer/src/rpc.rs so its test implementation matches real Soroban RPC getEvents semantics: capping returned events by limit, returning a pagination cursor when more events exist, and returning latest_ledger at tip rather than page end.

## Acceptance criteria

- [ ] FixtureSource::get_events enforces limit across events (not just ledger range) and emits a deterministic cursor when truncated
- [ ] FixtureSource sets latest_ledger_scanned to self.tip matching real Soroban RPC behavior
- [ ] Update and pass all backfill, reorg, and idempotency tests against the realistic FixtureSource

## Files

- `indexer/src/rpc.rs`
- `indexer/src/backfill.rs`
- `indexer/tests/idempotency.rs`
