---
title: "feat(governance): add TransferRegistryAdmin, TransferTreasuryAdmin, and UpgradeGovernance actions"
labels: [contract, security, enhancement, advanced]
epic: E24
wave: 6
depends_on: [0660]
---

## Summary

If GovernanceContract takes over admin of KeeperRegistry and Treasury, there is currently no timelocked path to rotate admin off GovernanceContract (e.g., to a v2 governance contract or emergency multisig) or to upgrade GovernanceContract's own WASM. Add TransferRegistryAdmin, TransferTreasuryAdmin, and UpgradeGovernance to GovernableAction.

## Acceptance criteria

- [ ] GovernableAction adds TransferRegistryAdmin(Address), TransferTreasuryAdmin(Address), and UpgradeGovernance(BytesN<32>).
- [ ] TransferRegistryAdmin and TransferTreasuryAdmin invoke propose_admin on the target contract so the incoming admin can accept safely without requiring dual-auth in execute_proposal.
- [ ] UpgradeGovernance emits an upgrade event, marks the proposal Executed before swapping WASM, and invokes env.deployer().update_current_contract_wasm.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/events.rs`
- `contracts/governance/src/test.rs`
