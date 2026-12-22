---
title: "fix(governance): read live total_supply from kprs_token for quorum calculation"
labels: [contract, bug, correctness, intermediate]
epic: E24
wave: 6
depends_on: [0651]
---

## Summary

GovernanceContract::initialize caches DataKey::TotalSupply once and never updates it, while total_token_supply falls back to 100M * ONE_TOKEN. As tokens are burned via GovernanceToken::burn or burn_from, quorum_threshold becomes permanently inflated and can freeze governance proposals from ever reaching quorum.

## Acceptance criteria

- [ ] GovernanceContract::total_token_supply queries kprs_token.total_supply() live (returning 0 or Result when uninitialized) and proposals snapshot total_supply at creation or read live supply consistently.
- [ ] DataKey::TotalSupply is removed or kept strictly as a per-proposal snapshot rather than a global stale constant.
- [ ] Test in contracts/governance/src/test.rs burns KPRS tokens and confirms quorum_threshold adjusts accordingly.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
