---
title: "docs(mainnet): populate docs/DEPLOYMENTS.md with verified mainnet addresses and hashes"
labels: [docs, contract, good-first-issue]
epic: E37
wave: 10
depends_on: [1071, 1072]
---

## Summary

docs/DEPLOYMENTS.md currently states Mainnet is Not yet deployed and only lists an older KeeperRegistry testnet ID. Update docs/DEPLOYMENTS.md with canonical Stellar Mainnet and current post-audit Testnet tables covering KeeperRegistry, Treasury, GovernanceContract, KprsToken, conditions, and Stellar Expert explorer links.

## Acceptance criteria

- [ ] Mainnet section lists verified contract IDs, WASM SHA-256 hashes, reward token SAC, fee parameters, and explorer links
- [ ] Testnet section reflects the post-audit v7+ dress-rehearsal deployment suite
- [ ] Every address and hash matches live RPC state and docs/MAINNET_READINESS.md

## Files

- `docs/DEPLOYMENTS.md`
