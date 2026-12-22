---
title: "feat(rust-sdk): add admin operations and all read-only views to KeeperRegistryClient"
labels: [rust-sdk, enhancement, intermediate]
epic: E29
wave: 8
depends_on: [0863, 0864]
---

## Summary

KeeperRegistryClient in rust-sdk/src/client.rs only implements 3 views (get_task, get_fee_bps, is_paused) and 1 admin call (set_fee_bps). Add all remaining admin calls (initialize, pause, unpause, set_min_reward, set_min_stake, set_dispute_window, set_reputation_floor, transfer_admin, upgrade, sweep_fees) and all remaining views (admin, reward_token_address, min_reward, fees_accrued, task_count, get_tasks, get_tasks_range, is_claimable, keeper_balance, keeper_stake, pending_unbond, min_stake, get_slash, dispute_window, pending_reward, reputation_floor, max_batch_size, max_pending_credits).

## Acceptance criteria

- [ ] KeeperRegistryClient exposes all registry admin entry points and every read-only view listed in contracts/keeper-registry/src/views.rs and batch.rs.
- [ ] Optional views (admin, reward_token_address, pending_unbond, get_slash) decode Option<T> cleanly from ScVal.
- [ ] Unit tests in rust-sdk/tests/registry_client_tests.rs verify every view and admin call against mock RpcTransport.

## Files

- `rust-sdk/src/client.rs`
- `rust-sdk/tests/registry_client_tests.rs`
