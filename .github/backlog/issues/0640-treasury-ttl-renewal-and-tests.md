---
title: "fix(treasury): ensure consistent persistent and instance TTL renewal across all paths"
labels: [contract, correctness, testing, intermediate]
epic: E23
wave: 6
depends_on: [0606, 0621]
---

## Summary

contracts/treasury/src/test/ lacks dedicated TTL archival tests verifying that RecipientShares, RecipientBalance, RecipientReceivedTotal, and instance config survive long idle periods with active traffic, and add_recipient/update_recipient_shares/distribute_balance must renew all relevant TTLs consistently.

## Acceptance criteria

- [ ] Treasury mutations consistently call bump_instance(&e) and extend_ttl on written RecipientShares, RecipientBalance, and RecipientReceivedTotal keys.
- [ ] New contracts/treasury/src/test/ttl.rs module tests advancing ledgers beyond INSTANCE_BUMP_LEDGERS and RECIPIENT_BALANCE_BUMP_LEDGERS across distribute_balance, withdraw, and admin reconfigurations.
- [ ] Treasury views never renew TTL.

## Files

- `contracts/treasury/src/internal.rs`
- `contracts/treasury/src/distribution.rs`
- `contracts/treasury/src/test/mod.rs`
- `contracts/treasury/src/test/ttl.rs`
