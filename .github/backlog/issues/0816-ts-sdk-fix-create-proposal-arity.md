---
title: "fix(sdk-ts): remove spurious eta argument from GovernanceClient.createProposal"
labels: [ts-sdk, bug, correctness, good-first-issue]
epic: E28
wave: 8
depends_on: []
---

## Summary

GovernanceClient.createProposal in packages/sdk-ts/src/governance/client.ts passes three arguments ([proposer, action, eta]) to create_proposal, while contracts/governance/src/lib.rs::create_proposal only accepts two arguments (proposer, action) and computes eta later in queue_proposal. Remove eta from CreateProposalParams and the RPC argument list.

## Acceptance criteria

- [ ] CreateProposalParams in packages/sdk-ts/src/governance/client.ts accepts { proposer, action, signer? } without eta.
- [ ] GovernanceClient.createProposal invokes create_proposal with exactly two ScVal arguments: addressArg(proposer) and actionToScVal(action).
- [ ] Governance tests in packages/sdk-ts/test/governance.test.ts verify the 2-argument call shape and reject legacy 3-argument assumptions.

## Files

- `packages/sdk-ts/src/governance/client.ts`
- `packages/sdk-ts/test/governance.test.ts`
- `packages/sdk-ts/test/support/fakeGovernance.ts`
