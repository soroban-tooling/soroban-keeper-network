---
title: "test(fuzz): add stateful fuzz target for governance proposal and timelock invariants"
labels: [contract, testing, security, advanced]
epic: E34
wave: 9
depends_on: []
---

## Summary

The current fuzz/fuzz_targets/governance.rs target checks isolated arithmetic rather than invoking GovernanceContract methods in contracts/governance/src/lib.rs. Add a stateful fuzz target driving create_proposal, vote, evaluate_proposal, queue_proposal, execute_proposal, and accept_admin across arbitrary ledger progressions and voter weights.

## Acceptance criteria

- [ ] New target governance_lifecycle is registered in fuzz/Cargo.toml and compiles under cargo fuzz build
- [ ] Invariants verify no proposal executes before eta, double voting is rejected, and tallies match BalanceAt snapshots
- [ ] Failed proposal executions emit ProposalExecFailed without corrupting proposal status or registry admin state

## Files

- `fuzz/fuzz_targets/governance_lifecycle.rs`
- `fuzz/Cargo.toml`
- `contracts/governance/src/lib.rs`
