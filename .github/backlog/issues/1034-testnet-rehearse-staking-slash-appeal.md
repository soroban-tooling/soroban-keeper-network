---
title: "test(testnet): rehearse keeper stake deposit, slash, appeal, and unbonding on testnet"
labels: [contract, staking, testing, intermediate]
epic: E35
wave: 10
depends_on: [1032]
---

## Summary

Validate the full staking and slashing lifecycle on live Stellar Testnet under multisig admin control. Run stake_deposit, multisig slash, keeper raise_slash_appeal, multisig resolve_slash_appeal (both upheld and overturned cases), and initiate_unbond through withdraw_stake.

## Acceptance criteria

- [ ] Overturned slash appeal restores slashed stake accurately and upheld appeal leaves slash permanent
- [ ] withdraw_stake rejects before unlock_ledger and succeeds cleanly once unbond delay elapses
- [ ] All staking and slashing events parse cleanly in the testnet indexer without schema errors

## Files

- `contracts/keeper-registry/src/staking.rs`
- `docs/STAKING_GUIDE.md`
- `docs/ADMIN_OPERATIONS.md`
