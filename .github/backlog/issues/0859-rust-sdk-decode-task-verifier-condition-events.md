---
title: "feat(rust-sdk): decode condition, verifier, and task-update events in events.rs"
labels: [rust-sdk, oracle, enhancement, intermediate]
epic: E29
wave: 8
depends_on: [0857]
---

## Summary

rust-sdk/src/events.rs misses 7 task/verifier/condition events emitted by contracts/keeper-registry/src/events.rs: ConditionNotMet, RewardIncreased, DeadlineExtended, VerificationFailed, VerifierAttached, VerifierUpdated, and OraclePriceConditionSet. Add typed structs, KeeperEvent variants, and decoders for all seven.

## Acceptance criteria

- [ ] decode_event decodes condfail:task, topup:task, extend:task, verfail:task, vattach:task, vupdate:task, and oracond:task.
- [ ] Struct fields match contracts/keeper-registry/src/events.rs types (including Option<Address> on VerifierUpdated and Symbol asset on OraclePriceConditionSet).
- [ ] All new event structs and KeeperEvent variants are re-exported from rust-sdk/src/lib.rs and covered by unit tests.

## Files

- `rust-sdk/src/events.rs`
- `rust-sdk/src/lib.rs`
- `rust-sdk/tests/client_tests.rs`
