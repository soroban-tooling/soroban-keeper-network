---
title: "feat(cli): support treasury distribution option in skn admin sweep-fees"
labels: [cli, enhancement, intermediate]
epic: E30
wave: 8
depends_on: []
---

## Summary

skn admin sweep-fees in packages/cli/src/commands/admin/index.ts transfers accrued fees to the treasury address without optionally triggering distribution, leaving swept funds idle until someone calls treasury.distribute. Add a --distribute flag that follows sweep_fees with treasury.distribute using openTreasury.

## Acceptance criteria

- [ ] skn admin sweep-fees --distribute verifies a C... treasury contract target, sweeps fees, and invokes TreasuryClient.distribute for the swept amount.
- [ ] Confirmation prompt and --json output clearly indicate both sweep_fees and distribute steps.
- [ ] Unit tests in packages/cli/test/admin.test.ts verify sweep-only and sweep-plus-distribute execution paths.

## Files

- `packages/cli/src/commands/admin/index.ts`
- `packages/cli/src/client.ts`
- `packages/cli/test/admin.test.ts`
