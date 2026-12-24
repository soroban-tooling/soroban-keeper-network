---
title: "fix(dashboard): align AdminPage CLI reference snippets with actual skn admin flags"
labels: [dashboard, cli, bug, good-first-issue]
epic: E31
wave: 8
depends_on: []
---

## Summary

The Administrative CLI Reference block in apps/dashboard/src/pages/Admin.tsx instructs operators to run invalid flags like --admin <ADMIN_KEY> and nonexistent commands like skn admin set-reputation-floor --floor <BPS>. Neither --admin nor set-reputation-floor exists in packages/cli/src/commands/admin/index.ts. Update AdminPage snippets to match exact skn admin subcommands and supported signer flags (--identity, --key-file, --confirm-mainnet).

## Acceptance criteria

- [ ] Every command snippet shown on AdminPage parses cleanly against packages/cli/src/commands/admin/index.ts.
- [ ] Mainnet warning and --confirm-mainnet / --identity usage are reflected accurately in the AdminPage reference block.
- [ ] A regression test verifies AdminPage CLI examples match ADMIN_COMMANDS exported by the CLI package.

## Files

- `apps/dashboard/src/pages/Admin.tsx`
- `apps/dashboard/src/pages/Admin.test.tsx`
- `packages/cli/src/commands/admin/index.ts`
