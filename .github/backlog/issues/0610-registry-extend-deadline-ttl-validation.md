---
title: "fix(keeper-registry): validate new_deadline against current time and recompute task ttl"
labels: [contract, bug, security, advanced]
epic: E23
wave: 6
depends_on: []
---

## Summary

KeeperRegistry::extend_deadline in contracts/keeper-registry/src/task.rs only checks new_deadline <= task.deadline, allowing an owner to extend an expired task to a timestamp still in the past (new_deadline <= now) and failing to recompute required_ttl_ledgers(&e, new_deadline). As a result, extending a task far into the future leaves task.ttl_ledgers untouched, risking persistent storage archival before the new deadline arrives and stranding escrowed rewards.

## Acceptance criteria

- [ ] extend_deadline rejects new_deadline <= e.ledger().timestamp() with KeeperError::DeadlinePassed.
- [ ] extend_deadline computes req_ttl = required_ttl_ledgers(&e, new_deadline) and updates task.ttl_ledgers to task.ttl_ledgers.max(req_ttl as u32) (returning ArithmeticOverflow if req_ttl exceeds u32::MAX) before calling save_task.
- [ ] Task status remains Pending or Claimed and save_task extends the Task entry TTL to at least the updated task.ttl_ledgers.

## Files

- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/internal.rs`
- `contracts/keeper-registry/src/test/register.rs`
