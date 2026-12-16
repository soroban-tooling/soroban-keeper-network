---
title: "feat(dashboard): display pending dispute credits and unlock ledgers on KeeperPage"
labels: [dashboard, staking, enhancement, intermediate]
epic: E31
wave: 8
depends_on: [0913]
---

## Summary

KeeperPage currently shows withdrawable balance, effective stake, and pending unbond, omitting pending execution credits locked inside the dispute window. Wire RegistryReader to read pendingReward(keeper) and display a breakdown table of pending credits with task ID link, net reward amount, unlock ledger countdown, and disputed status flag. This gives keepers visibility into when earned rewards become withdrawable.

## Acceptance criteria

- [ ] RegistryReader exposes pendingCredits(keeper) mapped to KeeperRegistryClient.pendingReward.
- [ ] KeeperPage renders a pending execution credits section showing task ID, stroop amount, unlock ledger, and whether each credit is disputed or ready to claim.
- [ ] Keeper.test.tsx verifies both empty and populated pending credit states including disputed items.

## Files

- `apps/dashboard/src/pages/Keeper.tsx`
- `apps/dashboard/src/data/types.ts`
- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/pages/Keeper.test.tsx`
