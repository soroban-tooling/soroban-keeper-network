---
title: "feat(cli): implement skn task show, list, claim, execute, and update-verifier subcommands"
labels: [cli, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0828, 0830]
---

## Summary

packages/cli/src/help.ts notes that skn task show, list, claim, and execute are not yet implemented, and update-verifier is also missing. Implement these subcommands in packages/cli/src/commands/task/ so operators and developers can inspect task queues and manually step through tasks from the CLI.

## Acceptance criteria

- [ ] skn task show <id> fetches and formats all Task fields including verifier and condition addresses.
- [ ] skn task list --from <id> --limit <n> uses getTasksRange (filtering optionally by --status) to list tasks cleanly.
- [ ] skn task claim <id>, skn task execute <id> --proof <hex>, and skn task update-verifier <id> [--verifier <C...> | --clear] wrap the corresponding SDK methods with mainnet confirmation.

## Files

- `packages/cli/src/commands/task/index.ts`
- `packages/cli/src/commands/task/view.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/task.test.ts`
