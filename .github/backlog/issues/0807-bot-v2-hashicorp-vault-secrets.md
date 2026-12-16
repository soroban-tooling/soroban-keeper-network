---
title: "feat(keeper-bot-v2): implement HashiCorp Vault secret backend"
labels: [keeper-bot, security, enhancement, advanced]
epic: E27
wave: 7
depends_on: []
---

## Summary

validateConfig in examples/keeper-bot-v2/src/config.ts accepts SECRET_BACKEND=vault and validates VAULT_ADDR, but neither KeeperBotV2 nor AccountPool actually fetches signing keys from Vault at startup. Implement a Vault KV v2 secret loader supporting token and AppRole authentication, secret path configuration, StrKey validation of retrieved seeds, and redaction via safeErrorMessage.

## Acceptance criteria

- [ ] Vault secret loader fetches one or more S... secret seeds from VAULT_ADDR using VAULT_TOKEN or AppRole credentials (VAULT_ROLE_ID and VAULT_SECRET_ID).
- [ ] Retrieved keys are validated with StrKey.isValidEd25519SecretSeed and hydrated into AccountPool before cross-field concurrency checks run.
- [ ] Vault HTTP errors, auth failures, and invalid key responses never log secret seeds or Vault tokens thanks to safeErrorMessage redaction.
- [ ] Unit tests against a local mock HTTP Vault server verify KV v2 single-key, multi-key pool, and auth-error handling.

## Files

- `examples/keeper-bot-v2/src/config.ts`
- `examples/keeper-bot-v2/src/accounts.ts`
- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/key-hygiene.test.ts`
