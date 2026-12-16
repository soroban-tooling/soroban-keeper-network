---
title: "feat(indexer): parse and persist execution dispute and reward finalization events"
labels: [indexer, staking, correctness, intermediate]
epic: E26
wave: 7
depends_on: [0734]
---

## Summary

Add DisputeWindowUpdated (disptwin, admin), ExecutionDisputed (exdisp, task), ExecutionDisputeResolved (exresolv, task), and RewardsFinalized (finalize, reward) to indexer/src/events.rs and ingest/parse.rs. Without these events, the indexer cannot distinguish pending-credit rewards from finalized withdrawable balances.

## Acceptance criteria

- [ ] Add EventType and EventPayload variants matching exact topic pairs and tuples for disptwin, exdisp, exresolv, and finalize
- [ ] Populate task_id and keeper_address columns on dispute and finalization rows in Store::insert_event
- [ ] Round-trip parser and state-fold tests verify dispute resolution and reward finalization tracking

## Files

- `indexer/src/events.rs`
- `indexer/src/ingest/parse.rs`
- `indexer/src/state.rs`
