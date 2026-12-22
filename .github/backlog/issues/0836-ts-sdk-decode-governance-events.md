---
title: "feat(sdk-ts): add typed Governance event decoders in governance/events.ts"
labels: [ts-sdk, enhancement, intermediate]
epic: E28
wave: 8
depends_on: [0815, 0819]
---

## Summary

packages/sdk-ts/src/governance/ lacks event decoding for governance lifecycle events emitted in contracts/governance/src/lib.rs and events.rs. Create src/governance/events.ts with typed decoders for governance_initialized, proposal_created, vote_cast, proposal_passed, proposal_defeated, proposal_queued, proposal_executed, and admin_migrated events.

## Acceptance criteria

- [ ] decodeGovernanceEvent decodes all event shapes emitted by contracts/governance/src/lib.rs and events.rs, returning Unknown for unrecognized topics.
- [ ] VoteCast event decodes voter, proposalId, VoteType (using fixed 0=Against, 1=For, 2=Abstain), and weight as bigint.
- [ ] Exports are added to src/governance/index.ts and tested in test/governance.test.ts.

## Files

- `packages/sdk-ts/src/governance/events.ts`
- `packages/sdk-ts/src/governance/index.ts`
- `packages/sdk-ts/test/governance.test.ts`
