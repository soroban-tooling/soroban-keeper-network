---
title: "test(keeper-registry): add archival safety and boundary tests for extend_deadline"
labels: [contract, testing, correctness, intermediate]
epic: E23
wave: 6
depends_on: [0610]
---

## Summary

contracts/keeper-registry/src/test/ttl.rs verifies initial register_task TTL provisioning against deadline, but lacks coverage for tasks whose deadline is extended well past their initial ttl_ledgers. Add regression tests advancing ledgers past the original deadline and TTL window after extend_deadline to confirm the task remains readable and refundable or executable.

## Acceptance criteria

- [ ] Test verifies extend_deadline rejects new_deadline <= current_ledger_timestamp even when new_deadline > task.deadline.
- [ ] Test advances ledger sequence past initial task.ttl_ledgers after extend_deadline and confirms load_task and expire_task still succeed without archival.
- [ ] Test checks overflow protection when an extreme future timestamp exceeds u32 TTL bounds.

## Files

- `contracts/keeper-registry/src/test/ttl.rs`
- `contracts/keeper-registry/src/test/register.rs`
