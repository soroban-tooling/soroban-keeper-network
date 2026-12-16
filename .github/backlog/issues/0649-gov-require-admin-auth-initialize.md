---
title: "fix(governance): require admin auth and validate addresses in initialize"
labels: [contract, bug, security, intermediate]
epic: E24
wave: 6
depends_on: []
---

## Summary

GovernanceContract::initialize in contracts/governance/src/lib.rs never calls admin.require_auth(), allowing any front-runner to initialize a freshly deployed governance contract with a malicious admin or attacker-controlled kprs_token address. Require admin.require_auth() and verify the configured token responds to total_supply() > 0 before committing state.

## Acceptance criteria

- [ ] GovernanceContract::initialize calls admin.require_auth() before writing any DataKey entries.
- [ ] initialize verifies kprs_token != registry and token_client.total_supply() > 0, returning InvalidParameterValue otherwise.
- [ ] contracts/governance/src/test.rs includes an explicit auth test without mock_all_auths confirming unauthorized initialize fails.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
