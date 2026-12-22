---
title: "fix(keeper-registry): remove KeeperStake entry when stake drops to zero"
labels: [contract, performance, staking, good-first-issue]
epic: E23
wave: 6
depends_on: []
---

## Summary

In contracts/keeper-registry/src/staking.rs, initiate_unbond and slash write 0i128 to DataKey::KeeperStake(keeper) and pay extend_ttl fees when a keeper's remaining bonded stake reaches zero. Removing the key when remaining == 0 avoids paying persistent archival rent on empty stake slots while keeper_stake_of still returns 0.

## Acceptance criteria

- [ ] initiate_unbond and slash remove DataKey::KeeperStake(keeper) when remaining == 0 instead of storing 0i128 and extending TTL.
- [ ] Non-zero remaining stake continues to store the balance and extend TTL.
- [ ] contracts/keeper-registry/src/test/staking.rs verifies keeper_stake(keeper) returns 0 and the storage key is absent after full unbond or full slash.

## Files

- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/test/staking.rs`
