---
title: "fix(governance): execute Treasury recipient and pause actions via cross-contract calls"
labels: [contract, bug, security, advanced]
epic: E24
wave: 6
depends_on: [0657, 0658]
---

## Summary

GovernanceContract::execute_proposal in contracts/governance/src/lib.rs silently ignores AddTreasuryRecipient, RemoveTreasuryRecipient, UpdateTreasuryShares, PauseTreasury, and UnpauseTreasury via the _ => {} arm. Wire all five actions to real cross-contract calls against DataKey::Treasury.

## Acceptance criteria

- [ ] execute_proposal invokes add_recipient, remove_recipient, update_recipient_shares, pause, and unpause on DataKey::Treasury passing env.current_contract_address() as admin.
- [ ] Treasury call failures emit emit_proposal_exec_failed and return an error without setting ProposalStatus::Executed.
- [ ] Tests verify all five Treasury GovernableAction variants against a live Treasury contract.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
