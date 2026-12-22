---
title: "feat(cli): add skn governance command group and propose subcommand"
labels: [cli, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0816, 0818]
---

## Summary

packages/cli has no governance command group for interacting with GovernanceContract. Create packages/cli/src/commands/governance/index.ts, wire openGovernance in src/client.ts and governanceContractId in settings/config, and implement skn governance propose supporting all 16 GovernableAction variants.

## Acceptance criteria

- [ ] skn governance propose accepts --action <name> plus action-specific flags (--bps, --min-reward, --floor-bps, --recipient, --shares-bps, --ledgers, --threshold, --wasm-hash).
- [ ] Pre-flight checks verify proposer's KPRS voting power meets proposalThreshold() locally before submitting.
- [ ] Returns created proposalId in both human and --json output and enforces --confirm-mainnet.

## Files

- `packages/cli/src/commands/governance/index.ts`
- `packages/cli/src/cli.ts`
- `packages/cli/src/client.ts`
- `packages/cli/src/config.ts`
- `packages/cli/src/settings.ts`
- `packages/cli/src/help.ts`
