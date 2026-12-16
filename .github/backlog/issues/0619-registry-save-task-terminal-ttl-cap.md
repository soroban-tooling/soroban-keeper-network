---
title: "fix(keeper-registry): stop over-extending TTL on terminal task states in save_task"
labels: [contract, performance, enhancement, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

save_task in contracts/keeper-registry/src/internal.rs unconditionally extends the Persistent Task entry TTL by task.ttl_ledgers even when execute_task, cancel_task, or expire_task sets status to Executed, Cancelled, or Expired. For long-lived tasks, this forces keepers and owners closing out tasks to pay full archival rent for maximum task TTL on dead records.

## Acceptance criteria

- [ ] save_task checks task.status and only extends Persistent TTL by task.ttl_ledgers for non-terminal states (Pending, Claimed).
- [ ] Terminal states (Executed, Cancelled, Expired) use a bounded short audit TTL (e.g. TERMINAL_TASK_TTL_LEDGERS) or avoid bumping beyond a minimal retention window.
- [ ] contracts/keeper-registry/src/test/ttl.rs verifies live tasks still retain full deadline-covering TTL while terminal tasks do not pay full task.ttl_ledgers extension.

## Files

- `contracts/keeper-registry/src/internal.rs`
- `contracts/keeper-registry/src/constants.rs`
- `contracts/keeper-registry/src/test/ttl.rs`
