---
title: "feat(cli): add skn governance vote, evaluate, queue, and execute subcommands"
labels: [cli, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0815, 0820, 0889]
---

## Summary

Extend the skn governance command group with vote, evaluate, queue, and execute subcommands so KPRS token holders and operators can drive the entire proposal lifecycle from the CLI.

## Acceptance criteria

- [ ] skn governance vote --proposal-id <id> --choice <for|against|abstain> maps choices to fixed VoteType (For=1, Against=0, Abstain=2) and submits vote().
- [ ] skn governance evaluate, queue, and execute invoke evaluateProposal, queueProposal, and executeProposal with clear pre-check diagnostics when voting is still active or timelock has not elapsed.
- [ ] Unit tests in packages/cli/test/governance.test.ts verify all four lifecycle subcommands in human and --json modes.

## Files

- `packages/cli/src/commands/governance/index.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/governance.test.ts`
