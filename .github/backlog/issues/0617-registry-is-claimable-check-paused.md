---
title: "fix(keeper-registry): return false in views is_claimable when contract is paused"
labels: [contract, bug, correctness, good-first-issue]
epic: E23
wave: 6
depends_on: []
---

## Summary

KeeperRegistry::is_claimable in contracts/keeper-registry/src/views.rs checks deadline, task status, lock window, and optional condition, but ignores DataKey::Paused. Because claim_task enforces require_not_paused(&e)?, keeper bots relying on is_claimable while the registry is paused submit transactions that fail on-chain and waste fees.

## Acceptance criteria

- [ ] views::is_claimable returns false immediately when DataKey::Paused is true.
- [ ] views::is_claimable matches claim_task state eligibility when unpaused.
- [ ] Test in contracts/keeper-registry/src/test/claim.rs confirms is_claimable toggles false on pause and back to true on unpause.

## Files

- `contracts/keeper-registry/src/views.rs`
- `contracts/keeper-registry/src/test/claim.rs`
