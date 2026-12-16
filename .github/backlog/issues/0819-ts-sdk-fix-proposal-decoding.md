---
title: "fix(sdk-ts): decode array-encoded ProposalStatus and full Proposal fields in scValToProposal"
labels: [ts-sdk, bug, correctness, intermediate]
epic: E28
wave: 8
depends_on: [0818]
---

## Summary

scValToProposal in packages/sdk-ts/src/governance/scval.ts omits createdAt, votingEnd, votesFor, votesAgainst, and votesAbstain from Proposal, and fails to decode Soroban's array-encoded unit enum (['Active']) for ProposalStatus, defaulting to a nonexistent ProposalStatus.Pending = 0. Align ProposalStatus with the 6 contract variants and decode every Proposal struct field cleanly.

## Acceptance criteria

- [ ] ProposalStatus matches contracts/governance/src/lib.rs (Active, Passed, Queued, Executed, Defeated, Cancelled).
- [ ] Proposal interface includes id, proposer, action, status, createdAt, votingEnd, eta, votesFor, votesAgainst, and votesAbstain with bigint types for u64/i128 fields.
- [ ] scValToProposal decodes ProposalStatus from string, single-element array ['Active'], or numeric form, and populates all 10 Proposal fields.
- [ ] Tests in packages/sdk-ts/test/governance.test.ts verify ScVal round-trip decoding for proposals in every status.

## Files

- `packages/sdk-ts/src/governance/types.ts`
- `packages/sdk-ts/src/governance/scval.ts`
- `packages/sdk-ts/test/governance.test.ts`
