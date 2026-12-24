---
title: "feat(cli): enforce mainnet preflight simulation fee ceiling and contract version verification"
labels: [cli, security, correctness, intermediate]
epic: E30
wave: 8
depends_on: [0905]
---

## Summary

While packages/cli/src/settings.ts enforces requireMainnetConfirmation, write commands do not verify on-chain contract ABI compatibility or cap simulated Soroban resource fees before signing. Add a shared preflight helper in packages/cli/src/client.ts that queries contract version() against SUPPORTED_CONTRACT_VERSIONS, runs transaction simulation, and aborts if estimated fees exceed --max-fee-stroops. Display the simulated footprint summary in confirmation prompts.

## Acceptance criteria

- [ ] All state-changing skn commands run RPC simulation and enforce --max-fee-stroops before prompting for confirmation or signing.
- [ ] Mainnet writes verify the target registry contract version() falls within SUPPORTED_CONTRACT_VERSIONS unless explicitly overridden.
- [ ] Preflight failures return distinct non-zero exit codes in packages/cli/src/exitCodes.ts with actionable diagnostics.

## Files

- `packages/cli/src/client.ts`
- `packages/cli/src/settings.ts`
- `packages/cli/src/exitCodes.ts`
- `packages/cli/src/commands/admin/index.ts`
