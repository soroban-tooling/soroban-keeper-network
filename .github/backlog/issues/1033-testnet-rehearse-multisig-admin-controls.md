---
title: "test(testnet): rehearse multisig pause, unpause, and parameter updates on testnet"
labels: [contract, security, testing, intermediate]
epic: E35
wave: 10
depends_on: [1032]
---

## Summary

Exercise routine and emergency admin entry points from the testnet multisig admin account to validate operational runbooks end-to-end. Submit threshold-signed pause, unpause, set_fee_bps, and set_min_reward calls and verify the indexer captures every emitted admin event.

## Acceptance criteria

- [ ] Multisig-signed pause, unpause, set_fee_bps, and set_min_reward transactions confirm on Stellar Testnet
- [ ] View queries is_paused(), get_fee_bps(), and min_reward() reflect each change immediately
- [ ] Indexer GET /v1/admin/config and GET /v1/events return the emitted admin events in ledger order

## Files

- `contracts/keeper-registry/src/admin.rs`
- `docs/ADMIN_OPERATIONS.md`
- `indexer/src/queries/`
