---
title: "feat(cli): add skn admin resolve-execution-dispute subcommand"
labels: [cli, staking, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0886]
---

## Summary

When a task owner disputes an execution within the dispute window, an admin must resolve it via resolve_execution_dispute, which is currently absent from packages/cli/src/commands/admin/index.ts. Add skn admin resolve-execution-dispute with task/credit inspection before confirmation.

## Acceptance criteria

- [ ] skn admin resolve-execution-dispute accepts --task-id <u64> and --uphold | --reject flags.
- [ ] Command reads getTask(taskId) and pendingReward(task.claimer) to display the disputed credit amount and claimer before prompting for confirmation.
- [ ] Calls client.resolveExecutionDispute and prints human or --json summary matching ADMIN_COMMANDS conventions.

## Files

- `packages/cli/src/commands/admin/index.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/admin.test.ts`
