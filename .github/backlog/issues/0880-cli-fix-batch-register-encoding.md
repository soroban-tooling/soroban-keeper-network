---
title: "fix(cli): encode BatchTaskParams task_type as ScVal::U32, add condition/verifier, and throw on invalid return"
labels: [cli, bug, correctness, intermediate]
epic: E30
wave: 8
depends_on: []
---

## Summary

toBatchTaskParams in packages/cli/src/commands/batch/register.ts encodes task_type as scvVec([scvSymbol(entry.taskType)]) instead of ScVal::U32, omits condition and verifier fields from the BatchTaskParams ScMap, and silently fabricates sequential task IDs when batch_register_tasks returns a non-array. Fix ScVal encoding to match contracts/keeper-registry/src/types.rs::BatchTaskParams and throw an error on unexpected return values.

## Acceptance criteria

- [ ] toBatchTaskParams encodes task_type as nativeToScVal(taskTypeId, { type: 'u32' }) matching TaskType enum discriminants 0..5.
- [ ] BatchTaskParams ScMap includes optional condition and verifier entries in strict alphabetical key order (calldata, condition, deadline, lock_ledgers, reward, task_type, ttl_ledgers, verifier) using Option ScVal encoding.
- [ ] runBatchRegister throws an explicit error instead of fabricating fake 1..N task IDs if batch_register_tasks does not return an array of IDs.
- [ ] Unit tests in packages/cli/test/batch-register.test.ts verify exact XDR ScMap keys, u32 task_type encoding, and unexpected-return rejection.

## Files

- `packages/cli/src/commands/batch/register.ts`
- `packages/cli/test/batch-register.test.ts`
