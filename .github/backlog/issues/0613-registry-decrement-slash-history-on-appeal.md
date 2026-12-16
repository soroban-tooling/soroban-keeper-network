---
title: "fix(keeper-registry): decrement SlashHistory when slash appeal is upheld"
labels: [contract, bug, staking, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

KeeperRegistry::slash calls write_slash_history in contracts/keeper-registry/src/internal.rs to increment SlashHistory.count and total_slashed. When resolve_slash_appeal in contracts/keeper-registry/src/staking.rs upholds a keeper's appeal (uphold_appeal: true) because the slash was erroneous, SlashHistory is never decremented, permanently tarnishing the keeper's on-chain track record.

## Acceptance criteria

- [ ] contracts/keeper-registry/src/internal.rs adds revert_slash_history(&e, &keeper, amount) using saturating subtraction on count and total_slashed, removing DataKey::SlashHistory(keeper) when count reaches 0 and bumping TTL otherwise.
- [ ] resolve_slash_appeal invokes revert_slash_history when uphold_appeal is true and leaves SlashHistory intact when uphold_appeal is false.
- [ ] contracts/keeper-registry/src/test/staking.rs verifies slash_history(keeper) returns (0, 0) after a sole slash is overturned.

## Files

- `contracts/keeper-registry/src/internal.rs`
- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/test/staking.rs`
