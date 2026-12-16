---
title: "feat(bot-v2): reconcile and resume interrupted claimed tasks on startup before new polling"
labels: [keeper-bot, correctness, advanced]
epic: E27
wave: 7
depends_on: [0783, 0796]
---

## Summary

Add startup reconciliation in KeeperBotV2::start() to load tasks stuck in Claimed state from TaskStateStore, inspect their current on-chain status via KeeperRegistry::get_task, and resume off-chain execution + execute_task if still claimed by one of the bot's accounts.

## Acceptance criteria

- [ ] Query on-chain status for any persisted Claimed tasks on startup before starting regular polling rounds
- [ ] Re-execute tasks still claimed by our AccountPool keys while marking already-executed/expired/re-claimed tasks accurately in DB
- [ ] Integration test simulates crash right after claim_task and verifies automatic recovery on restart

## Files

- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/db/store.ts`
- `examples/keeper-bot-v2/src/loop.ts`
