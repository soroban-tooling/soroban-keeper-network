---
title: "feat(cli): enforce mainnet safety review and non-default admin checks in skn deploy"
labels: [cli, security, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0895]
---

## Summary

Deploying to mainnet with a hot deployer key as admin or without reviewing exact WASM hashes and initialization parameters poses irreversible custody risks. Strengthen skn deploy --network mainnet with explicit parameter/hash review prompts, warnings when --admin defaults to the hot deployer key on mainnet, and optional --salt / deterministic deploy support.

## Acceptance criteria

- [ ] On mainnet, skn deploy warns loudly (or requires explicit --allow-hot-admin) when --admin equals the deployer address instead of a separate multisig/governance address.
- [ ] Confirmation output displays local SHA-256 WASM hashes computed prior to upload alongside all initialization arguments.
- [ ] Tests in packages/cli/test/deploy.test.ts verify mainnet confirmation gates and hot-admin warnings.

## Files

- `packages/cli/src/commands/deploy.ts`
- `packages/cli/src/settings.ts`
- `packages/cli/test/deploy.test.ts`
