---
title: "fix(governance): store DataKey::Treasury in initialize and expose treasury view"
labels: [contract, bug, correctness, good-first-issue]
epic: E24
wave: 6
depends_on: [0649]
---

## Summary

contracts/governance/src/lib.rs defines DataKey::Treasury and GovernableAction variants targeting the Treasury contract, but GovernanceContract::initialize only accepts (admin, kprs_token, registry) and never stores Treasury, making every treasury governance action unreachable.

## Acceptance criteria

- [ ] GovernanceContract::initialize accepts treasury: Address, validates treasury != kprs_token, stores DataKey::Treasury, and includes treasury in the initialization event.
- [ ] GovernanceContract::treasury(env) view returns Option<Address>.
- [ ] contracts/governance/src/test.rs setup() passes a real or generated treasury address and verifies treasury() returns it.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
