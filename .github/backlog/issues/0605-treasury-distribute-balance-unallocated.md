---
title: "fix(treasury): distribute unallocated balance swept from registry"
labels: [contract, bug, security, advanced]
epic: E23
wave: 6
depends_on: []
---

## Summary

Treasury::distribute in contracts/treasury/src/distribution.rs pulls tokens from the caller via transfer instead of distributing tokens already transferred directly to the treasury by KeeperRegistry::sweep_fees or KeeperRegistry::slash, stranding swept protocol fees and slashed collateral. Add DataKey::TotalUnwithdrawn liability tracking in types.rs, an unallocated_balance view in views.rs, and a permissionless distribute_balance entry point that splits token.balance(self) minus total_unwithdrawn across registered recipients.

## Acceptance criteria

- [ ] Treasury::unallocated_balance returns token.balance(&current_contract_address) saturating_sub DataKey::TotalUnwithdrawn without mutating storage.
- [ ] Treasury::distribute_balance splits the positive unallocated balance pro-rata across RecipientList using floor division and leaves rounding dust in the unallocated pool.
- [ ] Calling distribute_balance when paused or when RecipientList is empty returns ContractPaused or NoRecipients without changing balances.

## Files

- `contracts/treasury/src/distribution.rs`
- `contracts/treasury/src/types.rs`
- `contracts/treasury/src/internal.rs`
- `contracts/treasury/src/views.rs`
