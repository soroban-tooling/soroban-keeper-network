---
title: "fix(rust-sdk): fix KeeperClient::keeper_reputation panic and add effective_reputation"
labels: [rust-sdk, bug, correctness, good-first-issue]
epic: E29
wave: 8
depends_on: []
---

## Summary

KeeperClient::keeper_reputation in rust-sdk/src/client.rs attempts to deserialize the contract's return value as u32, which panics at runtime because the contract returns a ReputationRecord struct. Change keeper_reputation to return ReputationRecord, re-export ReputationRecord in rust-sdk/src/types.rs, and add effective_reputation to both KeeperClient and KeeperRegistryClient.

## Acceptance criteria

- [ ] ReputationRecord from keeper_registry is re-exported in rust-sdk/src/types.rs and rust-sdk/src/lib.rs.
- [ ] KeeperClient::keeper_reputation and KeeperClient::effective_reputation return ReputationRecord without panicking.
- [ ] KeeperRegistryClient exposes async keeper_reputation and effective_reputation views returning Result<ReputationRecord, RegistryClientError>.
- [ ] Tests in rust-sdk/tests/client_tests.rs verify score_bps, successes, missed_claims, and decayed effective_reputation.

## Files

- `rust-sdk/src/client.rs`
- `rust-sdk/src/types.rs`
- `rust-sdk/src/lib.rs`
- `rust-sdk/tests/client_tests.rs`
