---
title: "fix(keeper-registry): exclude self-executed tasks from reputation score inflation"
labels: [contract, security, correctness, advanced]
epic: E23
wave: 6
depends_on: [0612, 0615]
---

## Summary

Because register_task is permissionless and record_success in contracts/keeper-registry/src/reputation.rs increments unconditionally on every execute_task, any sybil address can register dust tasks to itself, claim and execute them in one block, and artificially reach a 10_000 bps score_bps to bypass reputation_floor. Skip reputation success/missed-claim accounting when keeper == task.owner and gate reputation credit on non-self execution.

## Acceptance criteria

- [ ] execute_task skips record_success when keeper == task.owner (while still paying net reward and accruing protocol fee).
- [ ] claim_task, cancel_task, and expire_task skip record_missed_claim when missed_claimer == task.owner.
- [ ] contracts/keeper-registry/src/test/reputation.rs tests that self-dealing does not raise score_bps above 0 while third-party execution updates normally.

## Files

- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/reputation.rs`
- `contracts/keeper-registry/src/test/reputation.rs`
