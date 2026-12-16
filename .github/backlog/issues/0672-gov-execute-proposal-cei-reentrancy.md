---
title: "fix(governance): enforce CEI ordering before cross-contract calls in execute_proposal"
labels: [contract, security, advanced]
epic: E24
wave: 6
depends_on: [0658, 0659, 0660]
---

## Summary

GovernanceContract::execute_proposal must prevent a target contract (or an upgrade hook) from re-entering execute_proposal on the same proposal_id mid-invocation. Persist ProposalStatus::Executed before cross-contract dispatch so Soroban's transaction atomicity rolls back both the status write and the dispatch on failure while blocking reentrant double-execution.

## Acceptance criteria

- [ ] execute_proposal sets proposal.status = ProposalStatus::Executed and writes DataKey::Proposal(proposal_id) before calling try_invoke_contract.
- [ ] If the cross-contract call fails, execute_proposal returns Err(GovernanceError::RegistryCallFailed) (rolling back the transaction atomically) or handles recoverable failure consistently without permitting reentrancy.
- [ ] Reentrancy test with a malicious target contract confirms nested execute_proposal calls are rejected.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
