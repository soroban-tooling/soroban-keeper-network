---
title: "feat(cli): export unsigned transaction XDR for hardware and multisig signing"
labels: [cli, security, enhancement, advanced]
epic: E30
wave: 8
depends_on: []
---

## Summary

Currently packages/cli/src/keys.ts only resolves raw ed25519 secret seeds via --key-file, --identity, or SKN_SECRET_KEY, blocking air-gapped hardware wallets and Stellar multisig admin accounts. Add an --unsigned-xdr output flag on state-changing admin, deploy, and task commands plus a dedicated skn tx submit-xdr command that submits externally signed envelopes. Ensure unsigned XDR generation simulates fees and footprint without requiring local signing material.

## Acceptance criteria

- [ ] Passing --unsigned-xdr to admin, deploy, or task write commands prints base64 unsigned TransactionEnvelope XDR and exits without calling resolveKey.
- [ ] skn tx submit-xdr validates network passphrase compatibility, checks signature presence, submits the signed XDR via RPC, and decodes any KeeperContractError.
- [ ] Unit tests in packages/cli/test/ cover unsigned XDR generation, signature threshold rejection, and JSON output mode without exposing key material.

## Files

- `packages/cli/src/keys.ts`
- `packages/cli/src/client.ts`
- `packages/cli/src/commands/admin/index.ts`
- `packages/cli/src/commands/deploy.ts`
- `packages/cli/src/cli.ts`
