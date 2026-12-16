---
title: "feat(sdk-ts): add queueProposal, evaluateProposal, and acceptAdmin to GovernanceClient"
labels: [ts-sdk, enhancement, intermediate]
epic: E28
wave: 8
depends_on: [0817, 0818, 0819]
---

## Summary

GovernanceClient in packages/sdk-ts/src/governance/client.ts only exposes initialize, createProposal, vote, and executeProposal, omitting evaluate_proposal, queue_proposal, and accept_admin from contracts/governance/src/lib.rs. Implement typed wrappers for these three state-changing entry points so integrators can drive the complete governance lifecycle and admin migration from TypeScript.

## Acceptance criteria

- [ ] evaluateProposal(params) invokes evaluate_proposal(proposalId) and returns decoded ProposalStatus.
- [ ] queueProposal(params) invokes queue_proposal(proposalId) and returns the queued execution eta as bigint.
- [ ] acceptAdmin(params) invokes accept_admin(currentAdmin, registry) with currentAdmin authorization and signer.
- [ ] Unit tests in packages/sdk-ts/test/governance.test.ts cover full propose -> vote -> evaluate -> queue -> execute and acceptAdmin flows.

## Files

- `packages/sdk-ts/src/governance/client.ts`
- `packages/sdk-ts/src/governance/types.ts`
- `packages/sdk-ts/test/governance.test.ts`
- `packages/sdk-ts/test/support/fakeGovernance.ts`
