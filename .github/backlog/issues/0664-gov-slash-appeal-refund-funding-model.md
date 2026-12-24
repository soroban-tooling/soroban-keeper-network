---
title: "fix(governance): fund upheld slash appeal refunds when governance owns registry admin"
labels: [contract, staking, security, advanced]
epic: E24
wave: 6
depends_on: [0631, 0661]
---

## Summary

When GovernanceContract executes ResolveSlashAppeal(slash_id, true), KeeperRegistry pulls record.amount from the refund source; if GovernanceContract is the registry admin and holds zero reward tokens, upheld appeals always fail! Integrate E23's authorized refund source or governance-held reserve so DAO-approved appeal refunds succeed reliably.

## Acceptance criteria

- [ ] GovernanceContract supports holding or routing reward_token funds (or specifying an authorized reserve/treasury source) when executing ResolveSlashAppeal(slash_id, true).
- [ ] A rejected appeal (uphold_appeal: false) requires zero token balance on GovernanceContract.
- [ ] End-to-end test demonstrates KeeperRegistry::slash -> raise_slash_appeal -> Governance ResolveSlashAppeal(true) refunding the keeper's stake.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/keeper-registry/src/staking.rs`
- `contracts/governance/src/test.rs`
