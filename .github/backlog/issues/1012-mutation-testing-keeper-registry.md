---
title: "test(mutation): run cargo-mutants on keeper-registry and kill surviving mutants"
labels: [contract, testing, correctness, advanced]
epic: E34
wave: 9
depends_on: []
---

## Summary

docs/MUTATION_TESTING.md evaluated cargo-mutants on paper for contracts/keeper-registry but no live baseline run has been executed against task.rs, staking.rs, batch.rs, or admin.rs. Run cargo-mutants across keeper-registry, triage unviable #[contractimpl] mutants, and add unit assertions to eliminate surviving mutants on money and auth paths.

## Acceptance criteria

- [ ] Full cargo-mutants run completes on contracts/keeper-registry and records caught, missed, and unviable counts in docs/MUTATION_TESTING.md
- [ ] Zero mutants survive in split_reward, authorization checks, or staking/slashing bounds checks
- [ ] Added regression tests pass under cargo test -p keeper-registry

## Files

- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/admin.rs`
- `docs/MUTATION_TESTING.md`
