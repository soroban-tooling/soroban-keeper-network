---
title: "fix(governance-token): extend TTLs on Vesting, Allowance, and instance across mutations"
labels: [contract, bug, security, intermediate]
epic: E24
wave: 6
depends_on: []
---

## Summary

GovernanceToken::initialize in contracts/governance-token/src/lib.rs writes DataKey::Vesting(core_team) without extending its TTL (risking archival long before the 2-year TEAM_VESTING_SECONDS schedule finishes), approve/transfer_from/burn_from never extend DataKey::Allowance TTL, and token mutations never extend instance storage TTL.

## Acceptance criteria

- [ ] initialize extends Persistent TTL on DataKey::Vesting(core_team) and every mutating entry point (approve, transfer, transfer_from, burn, burn_from) bumps instance TTL.
- [ ] approve extends Persistent TTL on DataKey::Allowance when amount > 0.
- [ ] Permissionless renew_vesting_ttl(id) and renew_balance_ttl(id) helpers allow keeping vesting schedules and checkpoints alive across multi-year horizons.

## Files

- `contracts/governance-token/src/lib.rs`
- `contracts/governance-token/src/test.rs`
