---
title: "feat(dashboard): expose taskType, lockLedgers, verifier, and condition inputs in RegisterTaskPage"
labels: [dashboard, enhancement, intermediate]
epic: E31
wave: 8
depends_on: [0910]
---

## Summary

apps/dashboard/src/wallet/WalletProvider.tsx hardcodes TaskType.Custom, lockLedgers = 120, and optionalAddressArg(undefined, condition) when building register_task arguments, preventing operators from registering Liquidation, Rebalance, OracleUpdate, or conditional tasks through the UI. Add validated fields for taskType, lockLedgers, and optional condition contract address to RegisterTaskInput and RegisterTaskPage. Validate condition and verifier addresses with StrKey.isValidContract.

## Acceptance criteria

- [ ] RegisterTaskPage allows selecting TaskType enum values, setting custom lockLedgers, and entering an optional condition contract ID.
- [ ] RegisterTaskInput and registrationArgs forward taskType, lockLedgers, verifier, and condition accurately into the built Soroban transaction.
- [ ] apps/dashboard/src/pages/RegisterTask.test.tsx covers validation errors for invalid condition addresses, zero lockLedgers, and fee re-estimation on field changes.

## Files

- `apps/dashboard/src/pages/RegisterTask.tsx`
- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/data/types.ts`
- `apps/dashboard/src/pages/RegisterTask.test.tsx`
