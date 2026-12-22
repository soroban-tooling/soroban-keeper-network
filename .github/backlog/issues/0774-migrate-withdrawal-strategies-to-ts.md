---
title: "refactor(bot-v2): migrate pluggable withdrawal strategies from bot/withdrawal.js into src/withdrawal.ts"
labels: [keeper-bot, enhancement, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

Port WithdrawalStrategy, FixedThresholdStrategy, FixedScheduleStrategy, FeeAwareThresholdStrategy, and WithdrawalManager from examples/keeper-bot-v2/bot/withdrawal.js into examples/keeper-bot-v2/src/withdrawal.ts with bigint-safe TypeScript interfaces.

## Acceptance criteria

- [ ] Create examples/keeper-bot-v2/src/withdrawal.ts implementing all three built-in strategies and WithdrawalManager
- [ ] Migrate test/withdrawal.test.js cases to TypeScript tests and verify exact threshold and schedule parity

## Files

- `examples/keeper-bot-v2/src/withdrawal.ts`
- `examples/keeper-bot-v2/bot/withdrawal.js`
- `examples/keeper-bot-v2/test/withdrawal.test.ts`
