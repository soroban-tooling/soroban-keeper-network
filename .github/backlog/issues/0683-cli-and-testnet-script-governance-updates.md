---
title: "fix(cli): update governance commands and testnet-governance-lifecycle script"
labels: [cli, tooling, enhancement, intermediate]
epic: E24
wave: 6
depends_on: [0657, 0663, 0665, 0681]
---

## Summary

scripts/testnet-governance-lifecycle.sh and packages/cli governance inspection/dispatch helpers assume the pre-E24 governance initialization and single-step admin migration. Update them for 4-arg initialize, two-step accept_registry_admin/accept_treasury_admin, and proposal cancellation.

## Acceptance criteria

- [ ] scripts/testnet-governance-lifecycle.sh deploys and initializes both Treasury and GovernanceContract, executes two-step admin handoff, and runs a live parameter change proposal.
- [ ] packages/cli commands handle Option address governance views and expanded GovernableAction display.
- [ ] shellcheck passes on scripts/testnet-governance-lifecycle.sh and packages/cli tests pass.

## Files

- `scripts/testnet-governance-lifecycle.sh`
- `packages/cli/src/client.ts`
- `packages/cli/src/commands/inspect.ts`
- `packages/cli/test/inspect.test.ts`
