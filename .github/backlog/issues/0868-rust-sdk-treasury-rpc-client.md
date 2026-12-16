---
title: "feat(rust-sdk): implement RPC-backed TreasuryRpcClient over RpcTransport"
labels: [rust-sdk, enhancement, intermediate]
epic: E29
wave: 8
depends_on: [0850]
---

## Summary

TreasuryClient in rust-sdk/src/treasury_client.rs only wraps in-process soroban_sdk::Env invocations and cannot talk to a live Soroban RPC node. Implement an async network-facing TreasuryRpcClient<T: RpcTransport> exposing all treasury mutations, views, and typed TreasuryError decoding.

## Acceptance criteria

- [ ] TreasuryRpcClient<T: RpcTransport> implements initialize, add_recipient, remove_recipient, update_recipient_shares, distribute, withdraw, pause, unpause, transfer_admin, upgrade, and all 8 read-only views.
- [ ] Contract errors decode into typed treasury::TreasuryError variants rather than raw strings.
- [ ] Unit tests in rust-sdk/tests/treasury_client_tests.rs verify RPC invocation and error decoding via mock RpcTransport.

## Files

- `rust-sdk/src/treasury_client.rs`
- `rust-sdk/src/lib.rs`
- `rust-sdk/tests/treasury_client_tests.rs`
