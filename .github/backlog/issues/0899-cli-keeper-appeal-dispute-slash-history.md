---
title: "feat(cli): add skn keeper appeal, slash-history, and skn task dispute-execution subcommands"
labels: [cli, staking, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0898]
---

## Summary

Keepers and task owners currently have no CLI workflow to raise slash appeals, inspect slash history, or dispute suspicious task executions within the dispute window. Add skn keeper appeal, skn keeper slash-history, and skn task dispute-execution subcommands.

## Acceptance criteria

- [ ] skn keeper slash-history [--keeper <addr>] reads slashHistory and pendingReward records.
- [ ] skn keeper appeal <slash-id> invokes raiseSlashAppeal after verifying slash record ownership and appeal window.
- [ ] skn task dispute-execution <task-id> invokes disputeExecution as task owner within the active dispute window.

## Files

- `packages/cli/src/commands/keeper/index.ts`
- `packages/cli/src/commands/keeper/stake.ts`
- `packages/cli/src/commands/task/index.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/keeper.test.ts`
