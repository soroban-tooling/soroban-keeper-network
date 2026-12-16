---
title: "feat(indexer): parse repfloor event and implement live keeper reputation tracking"
labels: [indexer, enhancement, correctness, intermediate]
epic: E26
wave: 7
depends_on: [0733, 0734]
---

## Summary

Add ReputationFloorUpdated (repfloor, admin) and fix the stubbed ReputationUpdated handling in indexer/src/ingest/parse.rs so reputation floor changes and keeper reputation trajectories are actually stored and folded. Compute live keeper reputation bps in state.rs from indexed execution, expiration, and dispute outcomes.

## Acceptance criteria

- [ ] Parse (repfloor, admin) events into EventPayload::ReputationFloorUpdated and fold current floor into AdminConfig
- [ ] Wire ReputationUpdated decoding (or remove dead stub if contract only emits repfloor) and compute keeper reputation metrics in KeeperSummary
- [ ] Tests verify AdminConfig and KeeperSummary match keeper-registry on-chain reputation calculations

## Files

- `indexer/src/events.rs`
- `indexer/src/ingest/parse.rs`
- `indexer/src/state.rs`
