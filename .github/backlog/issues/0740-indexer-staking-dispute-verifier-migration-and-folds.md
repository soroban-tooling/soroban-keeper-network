---
title: "feat(indexer): add schema migration and derived state folds for staking, disputes, and verifiers"
labels: [indexer, staking, enhancement, advanced]
epic: E26
wave: 7
depends_on: [0735, 0736, 0737, 0738, 0739]
---

## Summary

Add SQLite migration and projection queries in indexer/src/state.rs and store.rs to fold keeper stake balances, pending unbonds, slash appeals, dispute windows, and task verifiers from the immutable events table. Keep history-first design so folded state remains reproducible on replay.

## Acceptance criteria

- [ ] Add SQLite migration indexing event_type and task/keeper lookups needed for staking, slash, dispute, and verifier queries
- [ ] Implement deterministic state folds for KeeperStakeState, SlashRecord, DisputeState, and AdminConfig extended fields (min_stake, dispute_window_ledgers, reputation_floor_bps)
- [ ] Verify migration runs cleanly on both fresh and existing databases in indexer/tests/migrations.rs

## Files

- `indexer/migrations/0005_staking_verifier_disputes.sql`
- `indexer/src/state.rs`
- `indexer/src/store.rs`
- `indexer/tests/migrations.rs`
