---
title: "test(mutation): run cargo-mutants on governance and governance-token contracts"
labels: [contract, testing, correctness, advanced]
epic: E34
wave: 9
depends_on: [1012]
---

## Summary

contracts/governance/src/lib.rs and contracts/governance-token/src/lib.rs implement quorum, timelock, proposal state transitions, and vesting checkpoints with high sensitivity to off-by-one comparison bugs. Run cargo-mutants on both crates and add boundary tests to kill surviving mutants.

## Acceptance criteria

- [ ] cargo-mutants completes on both keeper-governance and governance-token crates and documents mutant kill rates
- [ ] Comparison mutants around voting_closed, in_timelock, can_execute, is_passed, and vesting cliff boundaries are killed
- [ ] Both crates pass cargo test cleanly after all test additions

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/types.rs`
- `contracts/governance-token/src/lib.rs`
- `contracts/governance-token/src/test.rs`
