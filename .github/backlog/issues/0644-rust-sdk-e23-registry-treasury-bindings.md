---
title: "feat(rust-sdk): add Rust SDK wrappers for distribute_balance and two-step admin"
labels: [rust-sdk, enhancement, intermediate]
epic: E23
wave: 6
depends_on: [0605, 0622, 0623, 0630]
---

## Summary

rust-sdk/src/treasury_client.rs and rust-sdk/src/client.rs wrap the pre-E23 contract ABIs. Add typed Rust SDK methods for Treasury::distribute_balance, unallocated_balance, propose_admin, accept_admin, and KeeperRegistry::renew_task_ttl with unit tests.

## Acceptance criteria

- [ ] rust-sdk/src/treasury_client.rs exposes distribute_balance, unallocated_balance, propose_admin, and accept_admin.
- [ ] rust-sdk/src/client.rs exposes propose_admin, accept_admin, matured_pending_rewards, and renew_task_ttl.
- [ ] cargo test --package soroban-keeper-sdk passes including new tests in rust-sdk/tests/treasury_client_tests.rs and registry_client_tests.rs.

## Files

- `rust-sdk/src/treasury_client.rs`
- `rust-sdk/src/client.rs`
- `rust-sdk/tests/treasury_client_tests.rs`
- `rust-sdk/tests/registry_client_tests.rs`
