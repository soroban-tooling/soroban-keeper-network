---
title: "fix(cli): prevent skn keeper withdraw from trapping matured PendingReward credits at 0n balance"
labels: [cli, bug, staking, intermediate]
epic: E30
wave: 8
depends_on: [0823]
---

## Summary

runKeeperWithdraw in packages/cli/src/commands/keeper/withdraw.ts skips withdrawal and prints 'Nothing to withdraw' whenever keeperBalance(keeper) === 0n, stranding matured PendingReward credits that require withdraw_rewards to run finalize_rewards. Check pendingReward and current ledger before returning early or prompting for --confirm-mainnet.

## Acceptance criteria

- [ ] When keeperBalance(keeper) === 0n, runKeeperWithdraw queries pendingReward(keeper) and current ledger sequence to detect matured undisputed credits.
- [ ] If matured credits exist (or pending credits exist when ledger lookup fails), runKeeperWithdraw enforces requireMainnetConfirmation and invokes withdrawRewards.
- [ ] If neither withdrawable balance nor matured pending credits exist, it still exits cleanly with zero transaction fees.
- [ ] Tests in packages/cli/test/keeper.test.ts cover 0n balance with matured credits, locked credits, and disputed credits.

## Files

- `packages/cli/src/commands/keeper/withdraw.ts`
- `packages/cli/test/keeper.test.ts`
