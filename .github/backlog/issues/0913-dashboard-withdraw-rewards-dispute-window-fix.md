---
title: "fix(dashboard): avoid skipping withdrawRewards when dispute_window holds pending credits"
labels: [dashboard, ts-sdk, bug, advanced]
epic: E31
wave: 8
depends_on: []
---

## Summary

When KeeperRegistry has dispute_window > 0, executed task payouts enter PendingCredit entries rather than keeper_balance until withdraw_rewards settles matured credits. Because packages/sdk-ts/src/methods/withdrawRewards.ts returns early when keeper_balance equals 0n and KeeperActions.tsx disables the Withdraw rewards button when balance === 0n, keepers cannot claim matured dispute-window payouts from the dashboard. Update both the SDK pre-check and KeeperActions.tsx to inspect pendingReward credits against the latest ledger.

## Acceptance criteria

- [ ] withdrawRewards checks both keeper_balance and matured non-disputed pending_reward entries before returning no_rewards_available.
- [ ] KeeperActions.tsx enables Withdraw rewards whenever keeper_balance > 0 or at least one undisputed pending credit has reached unlockLedger.
- [ ] Unit tests in packages/sdk-ts and apps/dashboard verify matured pending credits trigger withdraw_rewards when keeper_balance is zero.

## Files

- `packages/sdk-ts/src/methods/withdrawRewards.ts`
- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/components/KeeperActions.tsx`
- `apps/dashboard/src/pages/Keeper.tsx`
