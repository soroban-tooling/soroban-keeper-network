---
title: "test(testnet): rehearse KeeperRegistry WASM upgrade and rollback on testnet"
labels: [contract, testing, tooling, advanced]
epic: E35
wave: 10
depends_on: [1026]
---

## Summary

docs/MAINNET_READINESS.md requires live testnet evidence that contract upgrade and rollback operate safely without corrupting storage. Execute KeeperRegistry::upgrade to a higher-version test WASM with active tasks and stakes in storage, verify state deserialization, then roll back to the post-audit WASM.

## Acceptance criteria

- [ ] Upgrade and rollback transactions succeed on Stellar Testnet and emit Upgraded events with matching WASM hashes
- [ ] Pre-existing tasks, keeper_balance, and keeper_stake entries remain readable and spendable across both transitions
- [ ] Dated transaction links and operator observations are recorded in docs/UPGRADE_CHECKLIST.md or docs/DEPLOYMENTS.md

## Files

- `contracts/keeper-registry/src/admin.rs`
- `docs/UPGRADE_CHECKLIST.md`
- `docs/DEPLOYMENTS.md`
