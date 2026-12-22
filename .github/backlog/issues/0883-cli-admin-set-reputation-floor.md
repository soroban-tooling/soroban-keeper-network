---
title: "feat(cli): add skn admin set-reputation-floor subcommand"
labels: [cli, enhancement, good-first-issue]
epic: E30
wave: 8
depends_on: [0829]
---

## Summary

packages/cli/src/commands/admin/index.ts lacks the set-reputation-floor subcommand needed by mainnet operators to gate claims by keeper reliability. Add set-reputation-floor to ADMIN_COMMANDS, displaying current vs new basis points, enforcing 0..=10,000 validation, and requiring confirmation.

## Acceptance criteria

- [ ] skn admin set-reputation-floor accepts positional or --floor-bps / --bps argument in 0..=10,000 (throwing KeeperErrorCode.InvalidReputationFloor otherwise).
- [ ] Command reads current reputationFloor(), prints previous and new values, requires confirmation unless --yes, and invokes setReputationFloor.
- [ ] Help catalogue and packages/cli/test/admin.test.ts cover human and --json output.

## Files

- `packages/cli/src/commands/admin/index.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/admin.test.ts`
