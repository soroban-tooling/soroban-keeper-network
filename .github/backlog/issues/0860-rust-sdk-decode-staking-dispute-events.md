---
title: "feat(rust-sdk): decode staking, slashing, appeal, and execution dispute events in events.rs"
labels: [rust-sdk, staking, enhancement, intermediate]
epic: E29
wave: 8
depends_on: [0859]
---

## Summary

rust-sdk/src/events.rs currently lacks decoders for any staking, slashing, or execution-dispute events emitted by contracts/keeper-registry/src/events.rs. Add typed structs and KeeperEvent variants for StakeDeposited, UnbondInitiated, StakeWithdrawn, Slashed, SlashAppealRaised, SlashAppealResolved, ExecutionDisputed, ExecutionDisputeResolved, and RewardsFinalized.

## Acceptance criteria

- [ ] decode_event handles stkdep:stake, unbond:stake, stkwd:stake, slash:stake, appeal:stake, resolve:stake, exdisp:task, exresolv:task, and finalize:reward.
- [ ] Event structs preserve exact contract types (u64 slash_id, i128 amount, u32 unlock_ledger, Symbol reason, bool upheld).
- [ ] Unit tests validate decoding against live contract events emitted during staking/slashing test scenarios.

## Files

- `rust-sdk/src/events.rs`
- `rust-sdk/src/lib.rs`
- `rust-sdk/tests/staking.rs`
