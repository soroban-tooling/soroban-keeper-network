---
title: "feat(cli): support Stellar CLI seed-phrase identities and OS keychain or KMS signers"
labels: [cli, security, enhancement, advanced]
epic: E30
wave: 8
depends_on: [0905]
---

## Summary

In packages/cli/src/keys.ts, readIdentity currently rejects any Stellar CLI identity TOML file lacking a plaintext secret_key field, failing on seed-phrase and hardware-backed identities. Extend key resolution with a pluggable TransactionSigner abstraction supporting Stellar CLI hd-path/seed identities, OS keychain lookup, and external KMS/HSM signing hooks. Redact any transient credentials from error messages and stderr output.

## Acceptance criteria

- [ ] resolveSigner handles Stellar CLI TOML files with seed phrases and hardware derivation metadata alongside existing secret_key entries.
- [ ] An optional OS keychain or KMS signer provider flag integrates cleanly with packages/cli/src/client.ts via the SDK TransactionSigner interface.
- [ ] packages/cli/src/redact.ts and packages/cli/test/ verify that no mnemonic, seed, or token leaks into error objects or JSON output.

## Files

- `packages/cli/src/keys.ts`
- `packages/cli/src/client.ts`
- `packages/cli/src/redact.ts`
- `packages/cli/src/args.ts`
