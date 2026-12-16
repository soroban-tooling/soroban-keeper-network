---
title: "test(governance): add full cross-contract E2E suite with KeeperRegistry and Treasury"
labels: [contract, testing, security, advanced]
epic: E24
wave: 6
depends_on: [0658, 0659, 0660, 0661]
---

## Summary

contracts/governance/src/test.rs currently sets registry_id = Address::generate(&env) in setup() instead of deploying real KeeperRegistry and Treasury contracts, which hid the C-3 no-op bug in execute_proposal. Add keeper-treasury to dev-dependencies and build end-to-end tests executing real proposals against both contracts.

## Acceptance criteria

- [ ] contracts/governance/Cargo.toml adds keeper-treasury as a dev-dependency with testutils.
- [ ] Integration tests migrate admin of live KeeperRegistry and Treasury instances to GovernanceContract and execute SetFeeBps, PauseRegistry, AddTreasuryRecipient, SetMinStake, and UpgradeRegistry proposals.
- [ ] Assertions verify post-execution state directly on KeeperRegistry and Treasury views.

## Files

- `contracts/governance/Cargo.toml`
- `contracts/governance/src/test.rs`
