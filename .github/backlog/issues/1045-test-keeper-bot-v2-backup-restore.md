---
title: "ops(backup): test keeper-bot-v2 state backup and restore with measured RPO/RTO"
labels: [keeper-bot, observability, testing, intermediate]
epic: E35
wave: 10
depends_on: [1026]
---

## Summary

Operator state in examples/keeper-bot-v2/src/db/store.ts tracks candidate history, execution outcomes, and fee accounting across restarts. Snapshot the bot database during active testnet execution, restore it on a secondary instance, and measure RPO/RTO and idempotent resumption.

## Acceptance criteria

- [ ] Backup and restore succeed on live keeper-bot-v2 SQLite state with owner-only POSIX file permissions (mode 600) preserved
- [ ] Restored bot resumes polling without re-claiming or double-submitting already settled tasks
- [ ] Measured RPO, RTO, and exact backup commands are recorded in docs/OPERATING_KEEPER_BOT_V2.md

## Files

- `docs/OPERATING_KEEPER_BOT_V2.md`
- `examples/keeper-bot-v2/src/db/store.ts`
- `examples/keeper-bot-v2/src/db/client.ts`
