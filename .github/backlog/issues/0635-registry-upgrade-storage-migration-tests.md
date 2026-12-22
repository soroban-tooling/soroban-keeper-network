---
title: "test(keeper-registry): verify storage layout compatibility across contract upgrade"
labels: [contract, testing, security, intermediate]
epic: E23
wave: 6
depends_on: [0614, 0622]
---

## Summary

Adding PendingAdmin and updating SlashRecord fields in E23 changes storage structures on an existing mainnet deployment. Expand contracts/keeper-registry/src/test/storage_layout.rs and cross_contract.rs to verify that upgrading a deployed registry WASM preserves all existing Task, KeeperReward, KeeperStake, UnbondRequest, PendingCredit, and ReputationRecord entries.

## Acceptance criteria

- [ ] contracts/keeper-registry/src/test/storage_layout.rs snapshots XDR serialization of Task, PendingCredit, UnbondRequest, SlashHistory, and ReputationRecord.
- [ ] Upgrade test deploys v7-compatible state, upgrades via KeeperRegistry::upgrade, and verifies all pre-existing tasks, balances, stakes, and disputes remain readable and resolvable.
- [ ] Upgrade event emits before update_current_contract_wasm.

## Files

- `contracts/keeper-registry/src/test/storage_layout.rs`
- `contracts/keeper-registry/src/test/cross_contract.rs`
