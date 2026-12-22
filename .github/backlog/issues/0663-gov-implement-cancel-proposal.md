---
title: "feat(governance): implement cancel_proposal for proposer and admin"
labels: [contract, enhancement, security, intermediate]
epic: E24
wave: 6
depends_on: [0649]
---

## Summary

contracts/governance/src/lib.rs defines ProposalStatus::Cancelled and events.rs defines emit_proposal_cancelled, yet no cancel_proposal entry point exists. Malicious or obsolete proposals stuck in Active, Passed, or Queued state cannot be aborted before timelock execution.

## Acceptance criteria

- [ ] cancel_proposal(env, caller, proposal_id) requires caller auth and permits cancellation by proposal.proposer (while Active/Passed/Queued) or stored admin (emergency veto before Executed).
- [ ] Executed, Defeated, and already-Cancelled proposals cannot be cancelled and return a typed GovernanceError.
- [ ] cancel_proposal transitions status to ProposalStatus::Cancelled, bumps TTLs, and emits emit_proposal_cancelled.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/events.rs`
- `contracts/governance/src/test.rs`
