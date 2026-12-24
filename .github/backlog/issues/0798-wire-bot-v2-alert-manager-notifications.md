---
title: "feat(bot-v2): wire alerts.ts notifications for spend-ceiling, stake, and stuck-tx events"
labels: [keeper-bot, observability, good-first-issue]
epic: E27
wave: 7
depends_on: [0789, 0792]
---

## Summary

Integrate examples/keeper-bot-v2/src/alerts.ts into KeeperBotV2 so operators receive webhook/PagerDuty alerts on critical operational conditions: round spend ceiling tripped, keeper stake below min_stake, stuck transaction recovery failures, and repeated RPC errors.

## Acceptance criteria

- [ ] Configure alert webhook transport and cooldown deduplication from KeeperBotV2Config
- [ ] Dispatch typed alerts on ceiling hits, under-staked accounts, stuck transactions, and fatal round errors without leaking secret keys
- [ ] Verify alert triggers and redaction in src/alerts.test.ts

## Files

- `examples/keeper-bot-v2/src/alerts.ts`
- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/alerts.test.ts`
