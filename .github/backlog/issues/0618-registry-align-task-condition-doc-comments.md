---
title: "chore(docs): remove stale execute_task condition comment in types.rs"
labels: [contract, docs, good-first-issue]
epic: E23
wave: 6
depends_on: []
---

## Summary

In contracts/keeper-registry/src/types.rs, the doc comment on Task.condition contains a stale paragraph claiming both claim_task and execute_task check the condition and return ConditionFailed, immediately followed by a second comment stating it is evaluated only before claim_task and rejects with ConditionNotMet. Remove the conflicting stale text and align task.rs and docs/TASK_CONDITIONS_DESIGN.md.

## Acceptance criteria

- [ ] Task.condition doc comment in contracts/keeper-registry/src/types.rs accurately states condition evaluation occurs only in claim_task and returns KeeperError::ConditionNotMet.
- [ ] Stale ConditionFailed and execute_task condition references in types.rs and task.rs comments are removed.
- [ ] docs/TASK_CONDITIONS_DESIGN.md matches the implemented claim_task-only evaluation flow.

## Files

- `contracts/keeper-registry/src/types.rs`
- `contracts/keeper-registry/src/task.rs`
- `docs/TASK_CONDITIONS_DESIGN.md`
