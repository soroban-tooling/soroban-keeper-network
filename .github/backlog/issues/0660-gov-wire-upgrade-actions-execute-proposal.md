---
title: "fix(governance): wire UpgradeRegistry and UpgradeTreasury in execute_proposal"
labels: [contract, bug, security, advanced]
epic: E24
wave: 6
depends_on: [0658, 0659]
---

## Summary

UpgradeRegistry(BytesN<32>) and UpgradeTreasury(BytesN<32>) in GovernanceContract::execute_proposal fall through to _ => {}, leaving protocol contract upgrades non-functional under DAO control. Wire both variants to call upgrade(governance_addr, new_wasm_hash) on DataKey::Registry and DataKey::Treasury.

## Acceptance criteria

- [ ] execute_proposal invokes upgrade(env.current_contract_address(), new_wasm_hash) on DataKey::Registry for UpgradeRegistry and on DataKey::Treasury for UpgradeTreasury.
- [ ] Failed upgrades return RegistryCallFailed (or TreasuryCallFailed) without marking the proposal Executed.
- [ ] Integration tests upload a real WASM hash in Env and execute UpgradeRegistry and UpgradeTreasury end-to-end.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
