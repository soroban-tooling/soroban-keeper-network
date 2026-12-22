---
title: "feat(cli): add skn admin upgrade subcommand with WASM hash verification"
labels: [cli, security, enhancement, intermediate]
epic: E30
wave: 8
depends_on: []
---

## Summary

packages/cli/src/commands/admin/index.ts lacks the upgrade subcommand to swap the KeeperRegistry contract's installed WASM. Add skn admin upgrade accepting a 32-byte hex --wasm-hash or a local --wasm file (uploading WASM first and printing its SHA-256 hash before confirmation) and invoking upgrade.

## Acceptance criteria

- [ ] skn admin upgrade accepts either --wasm-hash <64-hex-chars> or --wasm <path> (computing SHA-256 and uploading WASM before invoking upgrade).
- [ ] Confirmation summary displays the target contractId, deployer/admin, and exact 64-char hex WASM hash.
- [ ] Invalid hex lengths or missing WASM files fail cleanly as UsageError before touching the network.
- [ ] Unit tests in packages/cli/test/admin.test.ts verify --wasm-hash and --wasm validation and upgrade invocation.

## Files

- `packages/cli/src/commands/admin/index.ts`
- `packages/cli/src/commands/deploy.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/admin.test.ts`
