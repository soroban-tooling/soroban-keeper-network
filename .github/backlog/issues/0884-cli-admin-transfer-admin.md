---
title: "feat(cli): add skn admin transfer-admin subcommand with dual-auth and unsigned XDR support"
labels: [cli, security, enhancement, advanced]
epic: E30
wave: 8
depends_on: [0838]
---

## Summary

transfer_admin on KeeperRegistry requires dual Soroban authorization from both the outgoing and incoming admin, and packages/cli/src/commands/admin/index.ts does not expose it yet. Add skn admin transfer-admin supporting either a second local signer (--new-admin-key-file / --new-admin-identity) or --unsigned-xdr export for multisig/governance co-signing.

## Acceptance criteria

- [ ] skn admin transfer-admin accepts --new-admin <G...|C...> and validates address format locally.
- [ ] When --new-admin-key-file or --new-admin-identity is supplied, it calls client.transferAdmin with both authSigners.
- [ ] When --unsigned-xdr is passed (e.g. for hardware/multisig incoming admin), it outputs the simulated unsigned transaction XDR without submitting.
- [ ] Tests in packages/cli/test/admin.test.ts cover dual-auth submission, unsigned XDR generation, and confirmation guards.

## Files

- `packages/cli/src/commands/admin/index.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/admin.test.ts`
