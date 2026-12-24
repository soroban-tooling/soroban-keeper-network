---
title: "fix(rust-sdk): add missing 9th condition argument to KeeperRegistryClient::register_task"
labels: [rust-sdk, bug, correctness, good-first-issue]
epic: E29
wave: 8
depends_on: []
---

## Summary

KeeperRegistryClient::register_task in rust-sdk/src/client.rs encodes only 8 arguments (stopping at verifier: Option<Address>), omitting the 9th condition: Option<Address> argument required by contracts/keeper-registry/src/task.rs::register_task. Add condition: Option<Address> to register_task and encode it as the 9th ScVal argument.

## Acceptance criteria

- [ ] KeeperRegistryClient::register_task accepts condition: Option<Address> as its final parameter.
- [ ] The generated InvocationRequest.args vector contains 9 ScVal elements matching contracts/keeper-registry/src/task.rs::register_task.
- [ ] Unit tests in rust-sdk/tests/registry_client_tests.rs verify both None and Some(condition_addr) ScVal encoding.

## Files

- `rust-sdk/src/client.rs`
- `rust-sdk/tests/registry_client_tests.rs`
