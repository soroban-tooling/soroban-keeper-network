---
title: "feat(indexer): parse and persist slashing and appeal events slash, appeal, and resolve"
labels: [indexer, staking, security, intermediate]
epic: E26
wave: 7
depends_on: [0736]
---

## Summary

Support Slashed (slash, stake), SlashAppealRaised (appeal, stake), and SlashAppealResolved (resolve, stake) events from contracts/keeper-registry/src/events.rs in indexer/src/events.rs and ingest/parse.rs so keeper stake reductions and governance appeals are indexed.

## Acceptance criteria

- [ ] Add EventType and EventPayload variants for slash (slash_id, keeper, amount, reason), appeal (slash_id, keeper), and resolve (slash_id, upheld)
- [ ] Index keeper address on slash and appeal events for per-keeper queries
- [ ] Unit tests validate exact topic and field decoding against contract event signatures

## Files

- `indexer/src/events.rs`
- `indexer/src/ingest/parse.rs`
