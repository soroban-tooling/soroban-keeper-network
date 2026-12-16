---
title: "feat(cli): support hardware wallet and Stellar CLI external signing via TransactionSigner adapter"
labels: [cli, security, enhancement, advanced]
epic: E30
wave: 8
depends_on: [0901]
---

## Summary

resolveKey in packages/cli/src/keys.ts rejects Stellar CLI identities that do not contain a plaintext secret_key field (such as seed-phrase or Ledger/hardware-backed identities). Introduce an external TransactionSigner adapter in keys.ts supporting Ledger/hardware signing via stellar CLI or WebHID/transport hooks without ever reading raw secret material.

## Acceptance criteria

- [ ] resolveSigner in keys.ts supports --hardware <identity> or hardware-backed Stellar identities by delegating signing to an external signer process (`stellar keys sign` / transport) returning signed XDR.
- [ ] Public key lookup works without plaintext secret_key extraction and secret-redaction checks pass.
- [ ] Unit tests mock external signer delegation, rejection on user cancel, and public-key mismatch errors.

## Files

- `packages/cli/src/keys.ts`
- `packages/cli/src/commands/session.ts`
- `packages/cli/src/args.ts`
- `packages/cli/test/redact.test.ts`
