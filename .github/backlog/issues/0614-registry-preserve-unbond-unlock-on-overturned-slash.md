---
title: "fix(keeper-registry): restore unbonding state on overturned slash appeal"
labels: [contract, bug, staking, advanced]
epic: E23
wave: 6
depends_on: [0613]
---

## Summary

When KeeperRegistry::slash in contracts/keeper-registry/src/staking.rs seizes tokens from a keeper's pending UnbondRequest and the keeper later wins resolve_slash_appeal(uphold_appeal: true), the full record.amount is restored into DataKey::KeeperStake instead of the unbonding queue. This forces an exonerated keeper to wait an extra UNBOND_DELAY_LEDGERS to withdraw collateral that had already been unbonding.

## Acceptance criteria

- [ ] SlashRecord in contracts/keeper-registry/src/types.rs records from_unbond: i128 and unbond_unlock_ledger: Option<u32> alongside amount.
- [ ] resolve_slash_appeal(uphold_appeal: true) restores (record.amount - record.from_unbond) to KeeperStake and restores record.from_unbond into DataKey::UnbondRequest with the original unlock_ledger when no conflicting newer UnbondRequest exists (or adds to KeeperStake if a newer unbond is active).
- [ ] Tests in contracts/keeper-registry/src/test/staking.rs verify an overturned partial or full unbond slash preserves the original unlock_ledger.

## Files

- `contracts/keeper-registry/src/types.rs`
- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/test/staking.rs`
