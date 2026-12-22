---
title: "feat(cli): add skn admin slash and resolve-slash-appeal subcommands"
labels: [cli, staking, enhancement, intermediate]
epic: E30
wave: 8
depends_on: []
---

## Summary

Admin staking enforcement requires skn admin slash and skn admin resolve-slash-appeal, neither of which is present in packages/cli/src/commands/admin/index.ts. Implement both subcommands with keeper/slash-record previews before confirmation.

## Acceptance criteria

- [ ] skn admin slash accepts --keeper <G...>, --amount <stroops>, --reason <symbol>, and --treasury <addr> (defaulting to profile treasuryContractId) and prints the keeper's current stake before confirmation.
- [ ] skn admin resolve-slash-appeal accepts --slash-id <u64> and --uphold | --reject, fetches getSlash(slashId) to display slash details, and calls resolveSlashAppeal.
- [ ] Missing or invalid symbol reasons (>9/32 chars) and non-existent slash IDs fail cleanly with descriptive errors.

## Files

- `packages/cli/src/commands/admin/index.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/admin.test.ts`
