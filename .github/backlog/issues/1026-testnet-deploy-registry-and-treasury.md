---
title: "ops(testnet): deploy post-fix KeeperRegistry v7 and Treasury to Stellar Testnet"
labels: [contract, tooling, docs, intermediate]
epic: E35
wave: 10
depends_on: [1025]
---

## Summary

Deploy the audited post-fix KeeperRegistry v7 and Treasury contracts to Stellar Testnet using scripts/deploy.sh or skn deploy. Initialize both contracts with native XLM SAC and approved testnet parameters, and record real contract IDs and WASM hashes in docs/DEPLOYMENTS.md.

## Acceptance criteria

- [ ] Live KeeperRegistry on Stellar Testnet returns version() == 7 and matches the post-audit WASM hash
- [ ] Live Treasury contract is initialized with matching reward token and test recipient shares
- [ ] docs/DEPLOYMENTS.md records real contract IDs, WASM hashes, initialization tx hashes, and explorer links

## Files

- `docs/DEPLOYMENTS.md`
- `scripts/deploy.sh`
- `packages/cli/src/commands/deploy.ts`
