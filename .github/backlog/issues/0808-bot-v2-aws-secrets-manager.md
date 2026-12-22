---
title: "feat(keeper-bot-v2): implement AWS Secrets Manager key hydration backend"
labels: [keeper-bot, security, enhancement, advanced]
epic: E27
wave: 7
depends_on: [0807]
---

## Summary

validateConfig in examples/keeper-bot-v2/src/config.ts accepts SECRET_BACKEND=aws_secrets_manager and validates AWS_SECRET_NAME, yet no runtime backend loads keys from AWS Secrets Manager. Implement an AWS Secrets Manager hydration module supporting single-secret and JSON array key pools via standard AWS credential chains and integrating cleanly into AccountPool.

## Acceptance criteria

- [ ] AWS Secrets Manager backend retrieves SecretString from AWS_SECRET_NAME (supporting plain S... string or JSON { signingKeys: [...] } payload).
- [ ] Startup validation fails cleanly with ConfigValidationError when retrieved secrets fail StrKey.isValidEd25519SecretSeed or pool size is smaller than maxConcurrentTasks.
- [ ] Raw AWS secret payloads and Stellar seeds are stripped from all error messages and startup logs.
- [ ] Unit tests with mocked AWS SDK / HTTP client cover JSON pool parsing, missing secret errors, and credential failure redaction.

## Files

- `examples/keeper-bot-v2/src/config.ts`
- `examples/keeper-bot-v2/src/accounts.ts`
- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/package.json`
