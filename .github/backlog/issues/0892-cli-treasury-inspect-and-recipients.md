---
title: "feat(cli): add skn treasury command group with inspect and recipients subcommands"
labels: [cli, enhancement, good-first-issue]
epic: E30
wave: 8
depends_on: []
---

## Summary

openTreasury exists in packages/cli/src/client.ts, yet there is no skn treasury command group to inspect protocol fee splits or balances. Create packages/cli/src/commands/treasury/index.ts and implement read-only inspect and recipients subcommands.

## Acceptance criteria

- [ ] skn treasury inspect prints admin, paused status, rewardTokenAddress, totalDistributed, and total recipient share bps.
- [ ] skn treasury recipients lists every registered recipient address with share bps, current withdrawable balance, and lifetime total received.
- [ ] Both subcommands work without a signing key and support --json output.

## Files

- `packages/cli/src/commands/treasury/index.ts`
- `packages/cli/src/cli.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/treasury.test.ts`
