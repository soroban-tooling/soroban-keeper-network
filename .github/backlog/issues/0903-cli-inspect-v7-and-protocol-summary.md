---
title: "feat(cli): update skn inspect to report v7 registry fields and optional treasury/governance state"
labels: [cli, observability, enhancement, good-first-issue]
epic: E30
wave: 8
depends_on: [0824, 0828, 0829, 0891, 0892]
---

## Summary

skn inspect in packages/cli/src/commands/inspect.ts displays basic v1-v5 registry fields but omits v7 settings (reputationFloor, maxPendingCredits, maxBatchSize) as well as configured treasury and governance contract summaries. Expand skn inspect summary and --json output to include the full protocol state.

## Acceptance criteria

- [ ] skn inspect reports reputationFloor, maxPendingCredits, maxBatchSize, minStake, and disputeWindow alongside existing registry views (falling back cleanly on older contracts).
- [ ] When treasuryContractId or governanceContractId are configured in the active profile, inspect includes their admin, pause state, and proposalCount / totalDistributed.
- [ ] Tests in packages/cli/test/inspect.test.ts verify v7 output and backward-compatible degradation on older contracts.

## Files

- `packages/cli/src/commands/inspect.ts`
- `packages/cli/test/inspect.test.ts`
