---
title: "fix(indexer): never advance checkpoint last_ledger to tip when getEvents page is truncated"
labels: [indexer, bug, correctness, advanced]
epic: E26
wave: 7
depends_on: [0726]
---

## Summary

Fix Backfiller::run_to_tip in indexer/src/backfill.rs where scanned_through takes page.latest_ledger_scanned.max(...) even when a getEvents call returned a partial/truncated page with an active cursor. Advance checkpoint last_ledger only after draining all cursor pages for the requested range or checkpoint strictly at the last fully drained ledger.

## Acceptance criteria

- [ ] Drain all cursor pages for a ledger window before writing Checkpoint { last_ledger } in Backfiller::run_to_tip
- [ ] If a subsequent cursor page fails mid-window, do not advance last_ledger past the highest ledger verified as completely ingested
- [ ] Add regression test simulating a truncated getEvents page at ledger N when RPC reports latestLedger at N+100 and assert zero missed events

## Files

- `indexer/src/backfill.rs`
- `indexer/src/rpc.rs`
