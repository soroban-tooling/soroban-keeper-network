---
title: "feat(bot-v2): wire WithdrawalManager into KeeperBotV2 post-round lifecycle"
labels: [keeper-bot, enhancement, intermediate]
epic: E27
wave: 7
depends_on: [0774, 0783, 0790]
---

## Summary

Wire WithdrawalManager and configured strategy (FixedThresholdStrategy, FixedScheduleStrategy, or FeeAwareThresholdStrategy) into KeeperBotV2 so each signing account in AccountPool checks its claimable reward balance and submits withdraw_rewards automatically.

## Acceptance criteria

- [ ] Instantiate configured WithdrawalStrategy from KeeperBotV2Config and evaluate every AccountPool publicKey after round completion
- [ ] Submit withdraw_rewards using the owning signing keypair and update withdrawal metrics and lastWithdrawalTimestamp
- [ ] Tests verify per-account reward withdrawal triggers when threshold or schedule criteria are met

## Files

- `examples/keeper-bot-v2/src/withdrawal.ts`
- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/config.ts`
