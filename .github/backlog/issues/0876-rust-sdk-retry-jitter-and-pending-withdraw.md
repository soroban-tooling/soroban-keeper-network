---
title: "fix(rust-sdk): add backoff jitter to RetryPolicy and pending-credit withdrawal check"
labels: [rust-sdk, bug, performance, good-first-issue]
epic: E29
wave: 8
depends_on: [0867]
---

## Summary

RetryPolicy::delay_for in rust-sdk/src/retry.rs uses deterministic exponential backoff without jitter, risking synchronized retry storms when multiple keepers hit an RPC outage, and SDK callers lack a helper to check matured pending_reward credits alongside keeper_balance. Add bounded jitter to RetryPolicy and a safe withdraw_available_rewards helper.

## Acceptance criteria

- [ ] RetryPolicy supports configurable jitter (bounded full or equal jitter) in delay_for while keeping deterministic tests via an injectable/seeded mode.
- [ ] KeeperRegistryClient::withdraw_available_rewards checks both keeper_balance and pending_reward credits before deciding whether rewards are withdrawable.
- [ ] Unit tests verify backoff bounds and zero-balance with matured pending credits behavior.

## Files

- `rust-sdk/src/retry.rs`
- `rust-sdk/src/client.rs`
- `rust-sdk/tests/client_tests.rs`
