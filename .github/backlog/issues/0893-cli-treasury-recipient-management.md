---
title: "feat(cli): add skn treasury add-recipient, remove-recipient, and update-shares subcommands"
labels: [cli, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0892]
---

## Summary

Add admin-only recipient management subcommands to skn treasury so operators can configure revenue splits on testnet and mainnet with local bps validation and confirmation prompts.

## Acceptance criteria

- [ ] skn treasury add-recipient --recipient <addr> --shares-bps <1..10000>, remove-recipient --recipient <addr>, and update-shares --recipient <addr> --shares-bps <1..10000> validate arguments locally.
- [ ] Commands verify signer matches treasury.admin(), print current vs new total share allocation, and require confirmation unless --yes is set.
- [ ] Tests in packages/cli/test/treasury.test.ts verify bps bounds, admin checks, and human/--json formatting.

## Files

- `packages/cli/src/commands/treasury/index.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/treasury.test.ts`
