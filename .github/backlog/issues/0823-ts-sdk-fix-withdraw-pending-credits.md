---
title: "fix(sdk-ts): prevent withdrawRewards from trapping matured PendingReward credits when keeperBalance is 0n"
labels: [ts-sdk, bug, staking, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

withdrawRewards in packages/sdk-ts/src/methods/withdrawRewards.ts reads keeper_balance and returns no_rewards_available whenever it equals 0n without calling withdraw_rewards. When a dispute window is configured, earned rewards sit in PendingReward until finalize_rewards runs inside withdraw_rewards, so matured credits are trapped whenever keeper_balance is 0n. Check pendingReward and current ledger before short-circuiting.

## Acceptance criteria

- [ ] When keeper_balance returns 0n, withdrawRewards checks pending_reward(keeper) and getLatestLedger() (when server is available) for any undisputed PendingCredit with unlockLedger <= currentLedger.
- [ ] If matured pending credits exist (or if pending_reward is non-empty and ledger check is unavailable), withdrawRewards proceeds to invoke withdraw_rewards rather than returning early.
- [ ] Older pre-v5 contracts without pending_reward fall back gracefully without failing withdrawRewards.
- [ ] Unit tests in packages/sdk-ts/test/withdrawRewards.test.ts cover 0n balance with matured credits, unmatured/disputed credits, and zero pending credits.

## Files

- `packages/sdk-ts/src/methods/withdrawRewards.ts`
- `packages/sdk-ts/src/methods/staking.ts`
- `packages/sdk-ts/test/withdrawRewards.test.ts`
