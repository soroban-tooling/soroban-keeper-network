---
title: "feat(dashboard): add Governance Proposals and Voting pages wired to GovernanceClient"
labels: [dashboard, enhancement, advanced]
epic: E31
wave: 8
depends_on: [0924]
---

## Summary

While packages/sdk-ts/src/governance ships full TypeScript support for KPRS proposals, voting, queuing, and timelock execution, the dashboard has no governance UI. Add lazy-loaded /governance and /governance/:proposalId routes displaying active and historical proposals, quorum/approval progress bars, timelock ETA, and Freighter-signed vote/queue/execute actions. Configure optional governanceContractId per network in apps/dashboard/src/config.tsx.

## Acceptance criteria

- [ ] NetworkConfig includes optional governanceContractId and governanceTokenContractId, showing an unconfigured state when omitted.
- [ ] Governance pages list proposals with status badges, vote tallies, and timelock countdowns, and allow token holders to cast For/Against/Abstain votes.
- [ ] Permissionless queue and execute buttons activate once voting closes or timelock matures, tested with mocked GovernanceClient responses.

## Files

- `apps/dashboard/src/pages/Governance.tsx`
- `apps/dashboard/src/pages/ProposalDetail.tsx`
- `apps/dashboard/src/config.tsx`
- `apps/dashboard/src/App.tsx`
- `apps/dashboard/src/components/Shell.tsx`
