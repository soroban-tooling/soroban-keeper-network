---
title: "feat(sdk-ts): add missing governance view methods to GovernanceClient"
labels: [ts-sdk, enhancement, intermediate]
epic: E28
wave: 8
depends_on: [0819]
---

## Summary

GovernanceClient in packages/sdk-ts/src/governance/client.ts lacks read-only wrappers for vote tallies, voter status, threshold checks, and governance config parameters exposed by contracts/governance/src/lib.rs. Add getTallies, hasVoted, getVote, isExecutable, isQuorumMet, isPassingThresholdMet, getProposalStatus, proposalCount, getRemainingDelay, getVotingPowerAt, and parameter views.

## Acceptance criteria

- [ ] GovernanceClient exposes getTallies, hasVoted, getVote (returning VoteRecord | undefined with VoteType and weight), isExecutable, isQuorumMet, isPassingThresholdMet, getProposalStatus, proposalCount, getRemainingDelay, and getVotingPowerAt.
- [ ] GovernanceClient exposes config/supply views: proposalThreshold, votingPeriod, timelockDelay, quorumBps, totalTokenSupply, and quorumThreshold.
- [ ] All read methods use READ_SOURCE_ACCOUNT via read() without requiring a signer and decode bigint/number/enum types consistently.

## Files

- `packages/sdk-ts/src/governance/client.ts`
- `packages/sdk-ts/src/governance/types.ts`
- `packages/sdk-ts/src/governance/scval.ts`
- `packages/sdk-ts/test/governance.test.ts`
