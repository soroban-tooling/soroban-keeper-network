---
title: "docs(sdk-ts): update README, VERSIONING.md, and TypeDoc output for v7 contract parity"
labels: [ts-sdk, docs, good-first-issue]
epic: E28
wave: 8
depends_on: [0825, 0846]
---

## Summary

packages/sdk-ts/README.md and VERSIONING.md still reference older contract VERSION 3/6 behavior and omit the updated GovernanceClient, batchRegisterTasks, ReputationRecord, and React hooks. Update documentation and verify TypeDoc generation passes with zero broken links or missing exports.

## Acceptance criteria

- [ ] packages/sdk-ts/VERSIONING.md documents contract VERSION 7 compatibility and the release mapping table.
- [ ] packages/sdk-ts/README.md includes working examples for KeeperRegistryClient v7 methods, GovernanceClient, TreasuryClient, event decoding, and React hooks.
- [ ] npm run docs:check in packages/sdk-ts exits with code 0.

## Files

- `packages/sdk-ts/README.md`
- `packages/sdk-ts/VERSIONING.md`
- `packages/sdk-ts/CONVENTIONS.md`
