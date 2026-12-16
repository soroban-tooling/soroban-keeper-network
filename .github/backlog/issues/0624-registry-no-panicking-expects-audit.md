---
title: "fix(keeper-registry): replace remaining expect panics in next_task_id and next_slash_id"
labels: [contract, correctness, security, good-first-issue]
epic: E23
wave: 6
depends_on: [0616]
---

## Summary

contracts/keeper-registry/src/internal.rs still uses .expect in next_task_id and next_slash_id rather than returning Result<u64, KeeperError>, and several entry points rely indirectly on reward_token() for NotInitialized detection instead of calling require_initialized(&e)? upfront. Enforce explicit require_initialized checks at the top of task and batch entry points and replace .expect calls with KeeperError::ArithmeticOverflow.

## Acceptance criteria

- [ ] next_task_id and next_slash_id return Result<u64, KeeperError> using checked_add(1).ok_or(KeeperError::ArithmeticOverflow).
- [ ] register_task, batch_register_tasks, claim_task, execute_task, increase_reward, extend_deadline, update_verifier, cancel_task, expire_task, and withdraw_rewards all execute require_initialized(&e)? before reading or mutating task storage.
- [ ] contracts/keeper-registry/src/test/not_initialized.rs passes for every entry point.

## Files

- `contracts/keeper-registry/src/internal.rs`
- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/batch.rs`
- `contracts/keeper-registry/src/test/not_initialized.rs`
