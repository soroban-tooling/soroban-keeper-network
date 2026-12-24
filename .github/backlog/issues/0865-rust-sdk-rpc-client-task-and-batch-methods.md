---
title: "feat(rust-sdk): add batch_register_tasks and task lifecycle methods to KeeperRegistryClient"
labels: [rust-sdk, enhancement, intermediate]
epic: E29
wave: 8
depends_on: [0856]
---

## Summary

The RPC-backed KeeperRegistryClient in rust-sdk/src/client.rs currently exposes only register_task, claim_task, execute_task, and withdraw_rewards for task mutations. Add batch_register_tasks, cancel_task, expire_task, extend_deadline, increase_reward, and update_verifier wrappers over self.write().

## Acceptance criteria

- [ ] KeeperRegistryClient exposes batch_register_tasks, cancel_task, expire_task, extend_deadline, increase_reward, and update_verifier.
- [ ] All methods attach CallContext and pass exact contract ScVal argument ordering.
- [ ] Tests in rust-sdk/tests/registry_client_tests.rs verify encoded function names and ScVal args for every method.

## Files

- `rust-sdk/src/client.rs`
- `rust-sdk/tests/registry_client_tests.rs`
