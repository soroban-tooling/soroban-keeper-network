---
title: "feat(rust-sdk): add staking, slashing, appeal, and dispute methods to KeeperRegistryClient"
labels: [rust-sdk, staking, enhancement, intermediate]
epic: E29
wave: 8
depends_on: []
---

## Summary

While in-process KeeperClient has full staking and dispute methods, the network-facing KeeperRegistryClient in rust-sdk/src/client.rs exposes none of them. Add async RPC wrappers for stake_deposit, initiate_unbond, withdraw_stake, slash, raise_slash_appeal, resolve_slash_appeal, dispute_execution, and resolve_execution_dispute.

## Acceptance criteria

- [ ] KeeperRegistryClient implements async wrappers for all 8 staking/slashing/dispute entry points over self.write().
- [ ] Return types decode i128 (withdraw_stake), u64 (slash), and () identically to KeeperClient.
- [ ] Unit tests in rust-sdk/tests/registry_client_tests.rs verify ScVal encoding and KeeperError decoding (MinStakeNotMet, UnbondNotReady, TooManyPendingCredits, etc.).

## Files

- `rust-sdk/src/client.rs`
- `rust-sdk/tests/registry_client_tests.rs`
