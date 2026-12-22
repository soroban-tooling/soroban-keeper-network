---
title: "feat(dashboard): add Treasury recipient withdrawal and permissionless sweep_fees actions"
labels: [dashboard, enhancement, intermediate]
epic: E31
wave: 8
depends_on: [0917, 0924]
---

## Summary

TreasuryPage is currently read-only even when a connected Freighter wallet is a configured Treasury recipient with a positive withdrawable balance, or when accrued registry fees are ready for distribution. Add a Withdraw Share button for matching connected recipient addresses via TreasuryClient.withdraw and a Sweep Fees action when registry feesAccrued exceeds zero.

## Acceptance criteria

- [ ] When the connected wallet matches a recipient row with balance > 0n, TreasuryPage enables a Withdraw Share action via Freighter.
- [ ] When registry feesAccrued > 0n and treasuryContractId is configured, operators can invoke sweep_fees or Treasury distribution.
- [ ] Treasury.test.tsx covers recipient wallet matching, disabled zero-balance state, and transaction error reporting.

## Files

- `apps/dashboard/src/pages/Treasury.tsx`
- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/pages/Treasury.test.tsx`
