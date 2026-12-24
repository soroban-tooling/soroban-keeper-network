---
title: "test(performance): benchmark indexer REST/WebSocket load and keeper latency on testnet"
labels: [indexer, performance, testing, intermediate]
epic: E35
wave: 10
depends_on: [1046]
---

## Summary

indexer/loadtest/run.mjs and indexer/loadtest/BASELINE.md establish throughput and p95 latency targets before mainnet exposure. Execute the load test against the live testnet soak instance while both keeper-bot-v2 nodes execute tasks, comparing observed p95 latencies and WebSocket fanout against docs/SLO.md.

## Acceptance criteria

- [ ] indexer/loadtest/run.mjs completes cleanly against live testnet data and records updated metrics in indexer/loadtest/BASELINE.json
- [ ] p95 REST response latency, WebSocket delivery lag, and keeper claim-to-execute times meet docs/SLO.md thresholds
- [ ] No 5xx responses, OOMs, or SQLite lock contention errors occur during sustained concurrent load

## Files

- `indexer/loadtest/run.mjs`
- `indexer/loadtest/BASELINE.json`
- `indexer/loadtest/BASELINE.md`
- `docs/SLO.md`
