---
title: "refactor(bot-v2): migrate LockWindowScheduler from bot/scheduling.js into src/scheduling.ts"
labels: [keeper-bot, enhancement, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

Port computeUnlockLedger and LockWindowScheduler from examples/keeper-bot-v2/bot/scheduling.js into strongly typed examples/keeper-bot-v2/src/scheduling.ts so candidate discovery and lock-expiry re-checks run natively in the TypeScript runtime.

## Acceptance criteria

- [ ] Create examples/keeper-bot-v2/src/scheduling.ts preserving computeUnlockLedger and targeted re-check scheduling semantics
- [ ] Migrate test/scheduling.test.js assertions to Vitest TypeScript tests and verify all pass

## Files

- `examples/keeper-bot-v2/src/scheduling.ts`
- `examples/keeper-bot-v2/bot/scheduling.js`
- `examples/keeper-bot-v2/test/scheduling.test.ts`
