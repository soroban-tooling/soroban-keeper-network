---
title: "feat(bot-v2): sweep and finalize pending keeper credits once dispute window expires"
labels: [keeper-bot, staking, enhancement, intermediate]
epic: E27
wave: 7
depends_on: [0774, 0786]
---

## Summary

Add post-dispute-window reward finalization to KeeperBotV2 so executed tasks with pending credits call KeeperRegistry::finalize_rewards once the dispute window closes. Without finalization, earned rewards remain locked in pending credits and withdraw_rewards sees zero balance.

## Acceptance criteria

- [ ] Track executed task IDs and their execution ledger/dispute window expiry in TaskStateStore
- [ ] Submit finalize_rewards for eligible un-disputed tasks across matching signing accounts before running withdrawal evaluation
- [ ] Tests verify pending credits are finalized on schedule and disputed tasks are skipped cleanly

## Files

- `examples/keeper-bot-v2/src/withdrawal.ts`
- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/db/store.ts`
