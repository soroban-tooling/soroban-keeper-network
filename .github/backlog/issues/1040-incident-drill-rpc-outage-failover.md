---
title: "ops(drill): execute and document Soroban RPC provider outage and failover drill"
labels: [observability, keeper-bot, indexer, intermediate]
epic: E35
wave: 10
depends_on: [1026]
---

## Summary

Single-provider Soroban RPC outages can stall both keeper-bot-v2 execution loops and indexer ingestion. Inject primary RPC HTTP errors and timeouts against the testnet stack, verify automated or runbook-driven failover to secondary RPC endpoints, and document the drill in incidents/drills/.

## Acceptance criteria

- [ ] incidents/drills/rpc-outage-failover.md documents detection time, KeeperRpcErrors alert firing, and failover completion
- [ ] keeper-bot-v2, indexer, and ops/contract-monitor resume normal polling against backup RPC without duplicate tx submissions
- [ ] docs/runbooks/rpc-outage.md is validated step-by-step against observed behavior

## Files

- `incidents/drills/rpc-outage-failover.md`
- `docs/runbooks/rpc-outage.md`
- `examples/keeper-bot-v2/src/config.ts`
- `ops/src/rpc.mjs`
