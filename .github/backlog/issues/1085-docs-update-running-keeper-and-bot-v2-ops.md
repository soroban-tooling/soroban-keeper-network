---
title: "docs(mainnet): update RUNNING_A_KEEPER.md and OPERATING_KEEPER_BOT_V2.md for mainnet"
labels: [docs, keeper-bot, intermediate]
epic: E37
wave: 10
depends_on: [1045, 1059, 1080]
---

## Summary

Keepers migrating from testnet to mainnet need authoritative instructions covering keeper-bot-v2 production hardening, v7 compatibility, and verified backup/restore procedures. Update docs/RUNNING_A_KEEPER.md and docs/OPERATING_KEEPER_BOT_V2.md to close resolved known issues and reflect mainnet configuration.

## Acceptance criteria

- [ ] docs/OPERATING_KEEPER_BOT_V2.md documents mainnet RPC failover, secret manager integration, bounded fees, and tested RPO/RTO backup steps
- [ ] docs/RUNNING_A_KEEPER.md clearly marks examples/keeper-bot as illustrative while directing production operators to keeper-bot-v2
- [ ] Every referenced environment variable matches examples/keeper-bot-v2/src/config.ts

## Files

- `docs/RUNNING_A_KEEPER.md`
- `docs/OPERATING_KEEPER_BOT_V2.md`
- `examples/keeper-bot-v2/src/config.ts`
