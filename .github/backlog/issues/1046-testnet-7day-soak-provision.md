---
title: "ops(soak): deploy 7-day testnet soak stack with two independent keeper-bot-v2 nodes"
labels: [keeper-bot, observability, tooling, advanced]
epic: E35
wave: 10
depends_on: [1027]
---

## Summary

Continuous multi-day soak testing validates stability across ledger resets, fee market fluctuations, and concurrent keeper competition. Stand up the ops/docker-compose.yml stack with two independently keyed keeper-bot-v2 instances, bounded fee ceilings, the live indexer, and ops/canary/index.mjs.

## Acceptance criteria

- [ ] Two distinct keeper-bot-v2 instances run concurrently on Stellar Testnet with separate accounts and bounded MAX_FEE_STROOPS
- [ ] Canary script continuously registers periodic tasks and measures end-to-end claim-to-execution latency
- [ ] Stack runs stably with zero unhandled crashes or memory leaks across the soak window

## Files

- `ops/docker-compose.yml`
- `ops/canary/index.mjs`
- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/fees.ts`
