---
title: "security(cli): re-verify skn CLI secret redaction and mainnet confirmation guards"
labels: [security, cli, testing, good-first-issue]
epic: E34
wave: 9
depends_on: []
---

## Summary

docs/CLI_SECURITY_REVIEW.md reviewed skn at an earlier baseline before final v7/treasury/mainnet release candidate adjustments. Re-verify packages/cli/src/redact.ts, keys.ts, and settings.ts across all admin and deploy commands to ensure zero secret leakage and strict --confirm-mainnet enforcement.

## Acceptance criteria

- [ ] All CLI output and error paths pass credentialed RPC URLs and Stellar secret seeds through redactSecrets
- [ ] Mainnet admin and deploy commands abort with zero RPC calls when --confirm-mainnet is omitted
- [ ] docs/CLI_SECURITY_REVIEW.md reflects the final audited commit and passing test suite

## Files

- `docs/CLI_SECURITY_REVIEW.md`
- `packages/cli/src/redact.ts`
- `packages/cli/src/settings.ts`
- `packages/cli/src/keys.ts`
