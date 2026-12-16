---
title: "ops(mainnet): deploy and initialize KeeperRegistry v7 and Treasury on Mainnet"
labels: [contract, tooling, security, advanced]
epic: E36
wave: 10
depends_on: [1057, 1069, 1070]
---

## Summary

Deploy the audited KeeperRegistry v7 and Treasury WASMs to Stellar Mainnet using skn deploy --network mainnet --confirm-mainnet and initialize them with the mainnet multisig admin, canonical reward SAC, and finalized economic parameters (fee_bps, min_reward, min_stake, dispute_window).

## Acceptance criteria

- [ ] Mainnet KeeperRegistry returns version() == 7, admin() == approved multisig, and finalized fee_bps/min_reward/min_stake/dispute_window
- [ ] Mainnet Treasury is initialized with multisig admin, matching reward token, and approved initial recipient shares
- [ ] Deployed contract IDs, WASM hashes, and initialization tx hashes are verified on Stellar Expert mainnet

## Files

- `docs/DEPLOYMENTS.md`
- `docs/MAINNET_READINESS.md`
- `packages/cli/src/commands/deploy.ts`
