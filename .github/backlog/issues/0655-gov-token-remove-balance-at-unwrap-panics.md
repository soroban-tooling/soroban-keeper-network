---
title: "fix(governance-token): replace panicking unwrap calls in balance_at and set_balance"
labels: [contract, bug, correctness, intermediate]
epic: E24
wave: 6
depends_on: [0654]
---

## Summary

GovernanceToken::balance_at and set_balance in contracts/governance-token/src/lib.rs call .unwrap() when loading DataKey::Checkpoint(id, mid) and Checkpoint(id, last_idx). If any historical checkpoint expires or is missing, binary search traps with an unhandled host panic instead of degrading safely or returning a typed error.

## Acceptance criteria

- [ ] balance_at replaces .unwrap() with safe Option matching (returning Result<i128, TokenError> or falling back cleanly to 0/last readable checkpoint).
- [ ] set_balance handles missing Checkpoint(id, last_idx) safely without .unwrap() and extends TTL on CheckpointCount and Checkpoint entries.
- [ ] Unit tests cover checkpoint queries before first mint, at exact checkpoint ledgers, between checkpoints, and after missing-checkpoint scenarios.

## Files

- `contracts/governance-token/src/lib.rs`
- `contracts/governance-token/src/test.rs`
