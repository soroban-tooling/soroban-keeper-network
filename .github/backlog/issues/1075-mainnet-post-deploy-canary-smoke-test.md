---
title: "test(mainnet): run non-destructive mainnet canary lifecycle smoke verification"
labels: [testing, keeper-bot, observability, intermediate]
epic: E36
wave: 10
depends_on: [1059, 1060, 1073, 1074]
---

## Summary

Execute a controlled canary task on live Stellar Mainnet using ops/canary/index.mjs and verify both independent keeper operators compete, claim, execute, and accumulate rewards while indexer, dashboard, and Grafana record the full lifecycle cleanly.

## Acceptance criteria

- [ ] Canary task completes register -> claim -> execute -> withdraw on Stellar Mainnet with verified explorer tx hashes
- [ ] Indexer /v1/tasks/{task_id} and WebSocket /v1/stream reflect every state transition within SLO
- [ ] Contract balance conservation holds on-chain after canary execution and withdrawal

## Files

- `ops/canary/index.mjs`
- `docs/MAINNET_READINESS.md`
- `docs/DEPLOYMENTS.md`
