---
title: "fix(governance-token): reject duplicate init recipients and track dynamic total_supply"
labels: [contract, bug, security, advanced]
epic: E24
wave: 6
depends_on: []
---

## Summary

GovernanceToken::initialize in contracts/governance-token/src/lib.rs calls Self::set_balance separately for early_keepers, treasury, core_team, and public_distribution; if any two addresses match, the later call overwrites the earlier allocation and permanently loses tokens while total_supply() remains hardcoded to TOTAL_SUPPLY. Additionally, burn and burn_from never decrement total_supply().

## Acceptance criteria

- [ ] TokenError::DuplicateRecipient is added and initialize rejects any pair of duplicate addresses among early_keepers, treasury, core_team, and public_distribution.
- [ ] DataKey::TotalSupply is initialized to TOTAL_SUPPLY and decremented atomically via checked_sub in burn and burn_from.
- [ ] total_supply(env) reads DataKey::TotalSupply (defaulting to 0 before initialize) and tests verify burn reduces total_supply() accurately.

## Files

- `contracts/governance-token/src/lib.rs`
- `contracts/governance-token/src/test.rs`
- `docs/ERRORS.md`
