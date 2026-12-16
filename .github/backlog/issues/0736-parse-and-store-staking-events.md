---
title: "feat(indexer): parse and persist staking events stkdep, unbond, stkwd, and minstk"
labels: [indexer, staking, enhancement, intermediate]
epic: E26
wave: 7
depends_on: [0734]
---

## Summary

Add StakeDeposited (stkdep, stake), UnbondInitiated (unbond, stake), StakeWithdrawn (stkwd, stake), and MinStakeUpdated (minstk, admin) from contracts/keeper-registry/src/events.rs to the indexer's EventType, EventPayload, and parse_event pipeline.

## Acceptance criteria

- [ ] Implement EventType::topics, as_str, parse, and parse_event arms for stkdep, unbond, stkwd, and minstk
- [ ] Ensure keeper_address and amount fields index cleanly in the events table for per-keeper filtering
- [ ] Round-trip tests confirm every staking event emitted by keeper-registry parses without error

## Files

- `indexer/src/events.rs`
- `indexer/src/ingest/parse.rs`
- `indexer/src/store.rs`
