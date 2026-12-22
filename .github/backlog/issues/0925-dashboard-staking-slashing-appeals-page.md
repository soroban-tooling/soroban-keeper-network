---
title: "feat(dashboard): add dedicated Staking, Unbonding, and Slash Appeals operator page"
labels: [dashboard, staking, enhancement, advanced]
epic: E31
wave: 8
depends_on: [0924]
---

## Summary

Keepers currently only have minimal stake/unbond buttons embedded inside KeeperPage with no visibility into protocol min_stake eligibility, slash appeal deadlines, or appeal submission. Add a lazy-loaded /staking route in App.tsx and Shell.tsx displaying bonded stake vs min_stake status, unbonding cooldown progress, full SlashRecord history, and Freighter-signed raise_slash_appeal actions. Include clear eligibility indicators before keepers attempt to claim tasks.

## Acceptance criteria

- [ ] A lazy-loaded /staking route renders keeper stake status against min_stake, pending unbond unlock countdown, and slash appeal windows.
- [ ] Slashed keepers can submit raise_slash_appeal transactions within the dispute window directly from the UI via WalletProvider.
- [ ] Unit tests verify appeal eligibility gating when the dispute window has expired or an appeal was already raised.

## Files

- `apps/dashboard/src/pages/Staking.tsx`
- `apps/dashboard/src/App.tsx`
- `apps/dashboard/src/components/Shell.tsx`
- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/data/types.ts`
