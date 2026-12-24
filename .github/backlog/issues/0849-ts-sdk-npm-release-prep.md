---
title: "chore(sdk-ts): prepare @soroban-keeper-network/sdk and indexer-client for npm release"
labels: [ts-sdk, indexer, tooling, good-first-issue]
epic: E28
wave: 8
depends_on: [0839, 0846, 0847, 0848]
---

## Summary

Audit package metadata, exports maps, sideEffects flags, CHANGELOG entries, and npm tarball contents for @soroban-keeper-network/sdk and @soroban-keeper-network/indexer-client prior to publishing to npm. Ensure clean builds, lints, and tree-shakeable ESM artifacts.

## Acceptance criteria

- [ ] Both package.json files declare sideEffects: false, repository, license, engines, and verified exports maps matching built dist/ files.
- [ ] CHANGELOG.md in packages/sdk-ts documents all v7 breaking fixes (VoteType, createProposal, keeperReputation) and new features.
- [ ] npm run build, npm run lint, npm test, and npm pack --dry-run succeed with no test or source leakage in the packed tarballs.

## Files

- `packages/sdk-ts/package.json`
- `packages/sdk-ts/CHANGELOG.md`
- `packages/indexer-client/package.json`
- `packages/indexer-client/README.md`
