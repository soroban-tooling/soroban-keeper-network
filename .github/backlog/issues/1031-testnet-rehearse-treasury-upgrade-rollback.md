---
title: "test(testnet): rehearse Treasury WASM upgrade and rollback with active balances"
labels: [contract, testing, intermediate]
epic: E35
wave: 10
depends_on: [1026]
---

## Summary

Verify that Treasury::upgrade and rollback preserve configured recipient shares, total_distributed accounting, and unclaimed recipient_balance entries on Stellar Testnet. Execute a test WASM upgrade followed by rollback to the audited WASM and confirm recipient withdrawals still succeed.

## Acceptance criteria

- [ ] Treasury upgrade and rollback transactions confirm on Stellar Testnet with Upgraded events recorded
- [ ] Recipient shares and unclaimed balances match pre-upgrade snapshots and withdraw cleanly after rollback
- [ ] Tx hashes and operator verification notes are logged in docs/DEPLOYMENTS.md

## Files

- `contracts/treasury/src/admin.rs`
- `docs/UPGRADE_CHECKLIST.md`
- `docs/DEPLOYMENTS.md`
