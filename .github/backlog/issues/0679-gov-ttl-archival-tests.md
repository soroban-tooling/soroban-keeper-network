---
title: "test(governance): verify TTL renewal on proposals, votes, and token vesting entries"
labels: [contract, testing, correctness, intermediate]
epic: E24
wave: 6
depends_on: [0654, 0668]
---

## Summary

Governance proposals span days across voting and timelock delays, and GovernanceToken vesting spans 2 years, yet neither contracts/governance/src/test.rs nor contracts/governance-token/src/test.rs advances ledgers past TTL thresholds to verify storage entries stay unarchived.

## Acceptance criteria

- [ ] Governance tests verify instance, Proposal, and Vote entries have their TTL renewed across create_proposal, vote, evaluate_proposal, queue_proposal, and execute_proposal.
- [ ] GovernanceToken tests verify Vesting, Allowance, Balance, CheckpointCount, and Checkpoint TTLs survive ledger advances past bump thresholds.
- [ ] Read-only views are confirmed not to mutate TTLs.

## Files

- `contracts/governance/src/test.rs`
- `contracts/governance-token/src/test.rs`
