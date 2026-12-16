---
title: "feat(rust-sdk): update governance_client.rs for expanded GovernableAction and treasury"
labels: [rust-sdk, enhancement, intermediate]
epic: E24
wave: 6
depends_on: [0657, 0661, 0662, 0663, 0667]
---

## Summary

rust-sdk/src/governance_client.rs must reflect the updated GovernanceContract ABI including the treasury address in initialize, cancel_proposal, Option address views, and the expanded GovernableAction variants.

## Acceptance criteria

- [ ] rust-sdk/src/governance_client.rs updates GovernableAction enum and adds cancel_proposal, treasury, accept_registry_admin, and accept_treasury_admin.
- [ ] rust-sdk/src/types.rs and governance_client_tests.rs match the updated contract signatures.
- [ ] cargo test --package soroban-keeper-sdk passes.

## Files

- `rust-sdk/src/governance_client.rs`
- `rust-sdk/src/types.rs`
- `rust-sdk/tests/governance_client_tests.rs`
