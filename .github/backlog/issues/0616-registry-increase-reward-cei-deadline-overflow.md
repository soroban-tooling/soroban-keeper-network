---
title: "fix(keeper-registry): enforce CEI, deadline check, and typed overflow in increase_reward"
labels: [contract, bug, security, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

KeeperRegistry::increase_reward in contracts/keeper-registry/src/task.rs violates Checks-Effects-Interactions by transferring tokens before updating task.reward, panics with .expect on i128 overflow instead of returning KeeperError::ArithmeticOverflow, and omits an e.ledger().timestamp() >= task.deadline check. A malicious token or overflow could cause an unhandled trap or let an owner top up an already-expired task.

## Acceptance criteria

- [ ] increase_reward rejects tasks where e.ledger().timestamp() >= task.deadline with KeeperError::DeadlinePassed.
- [ ] task.reward.checked_add(additional).ok_or(KeeperError::ArithmeticOverflow)? and save_task execute before reward_token(&e)?.transfer.
- [ ] Unit tests in contracts/keeper-registry/src/test/register.rs verify DeadlinePassed, ArithmeticOverflow (no panic), and CEI ordering.

## Files

- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/test/register.rs`
