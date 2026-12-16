---
title: "fix(keeper-registry): reject self and token destinations in sweep_fees and slash"
labels: [contract, bug, security, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

KeeperRegistry::sweep_fees in contracts/keeper-registry/src/admin.rs and KeeperRegistry::slash in contracts/keeper-registry/src/staking.rs allow passing the registry's own address or the reward token contract address as treasury. A self-transfer reduces FeesAccrued or KeeperStake while keeping the tokens inside the registry, breaking solvency invariant I-1 and stranding funds; a transfer to the token contract permanently burns them. Add destination validation rejecting current_contract_address and reward_token.

## Acceptance criteria

- [ ] KeeperError::InvalidDestination is added at the next free discriminant in contracts/keeper-registry/src/errors.rs and documented in docs/ERRORS.md.
- [ ] sweep_fees and slash return Err(KeeperError::InvalidDestination) before mutating FeesAccrued or stake when treasury equals current_contract_address or reward_token.
- [ ] Unit tests in test/withdraw.rs and test/staking.rs verify both invalid destinations are rejected with no state mutation.

## Files

- `contracts/keeper-registry/src/admin.rs`
- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/errors.rs`
- `docs/ERRORS.md`
