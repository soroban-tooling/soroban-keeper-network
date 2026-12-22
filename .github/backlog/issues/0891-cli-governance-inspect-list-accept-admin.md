---
title: "feat(cli): add skn governance inspect, list, and accept-admin subcommands"
labels: [cli, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0821, 0890]
---

## Summary

Operators need read-only visibility into active and queued governance proposals as well as a safe CLI command to execute the registry admin-migration handshake. Add skn governance inspect, list, and accept-admin subcommands.

## Acceptance criteria

- [ ] skn governance inspect <proposal-id> prints proposal action, status, votes (for/against/abstain), quorum met, passing threshold met, and remaining timelock delay.
- [ ] skn governance list iterates proposalCount() (with optional --status and --limit filters) to tabulate proposals cleanly.
- [ ] skn governance accept-admin --registry <C...> calls GovernanceClient.acceptAdmin after explicit admin confirmation.

## Files

- `packages/cli/src/commands/governance/index.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/governance.test.ts`
