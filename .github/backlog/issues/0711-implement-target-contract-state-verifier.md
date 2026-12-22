---
title: "feat(verifier): implement target-contract state callback reference verifier"
labels: [contract, enhancement, correctness, advanced]
epic: E25
wave: 6
depends_on: []
---

## Summary

Create the Soroban target-contract state/callback verifier in contracts/verifiers/target-state/src/lib.rs to verify that an external Soroban protocol contract reflects the expected post-execution state for (task_id, keeper). Uses env.try_invoke_contract so a reverting or missing target contract maps cleanly to false rather than aborting execute_task.

## Acceptance criteria

- [ ] Decode target contract address, callback symbol, and expected commitment from proof without panicking on invalid lengths
- [ ] Invoke the target contract state view via env.try_invoke_contract passing (task_id, keeper) context
- [ ] Tests cover matching target state, mismatched state returning false, and panicking target contract isolation

## Files

- `contracts/verifiers/target-state/Cargo.toml`
- `contracts/verifiers/target-state/src/lib.rs`
- `contracts/verifiers/target-state/src/test.rs`
