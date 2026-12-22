---
title: "test(testnet): rehearse sweep_fees to Treasury distribute and recipient withdraw"
labels: [contract, testing, intermediate]
epic: E35
wave: 10
depends_on: [1033]
---

## Summary

End-to-end fee routing spans KeeperRegistry::sweep_fees, Treasury::distribute, and Treasury::withdraw. Rehearse multisig fee sweeping from testnet registry into the Treasury contract, trigger pro-rata distribution across multiple recipients, and verify each recipient withdraws its exact share.

## Acceptance criteria

- [ ] Multisig sweep_fees transfers accrued protocol fees without touching escrowed task rewards or keeper balances
- [ ] Treasury::distribute allocates pro-rata balances across configured recipients matching recipient_shares
- [ ] Every recipient successfully executes Treasury::withdraw on Stellar Testnet with exact token balance reconciliation

## Files

- `contracts/keeper-registry/src/admin.rs`
- `contracts/treasury/src/distribution.rs`
- `docs/TREASURY.md`
