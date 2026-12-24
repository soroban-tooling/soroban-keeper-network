---
title: "test(indexer): run loadtest harness against WAL SQLite and hardened limits and refresh BASELINE"
labels: [indexer, performance, testing, intermediate]
epic: E26
wave: 7
depends_on: [0750, 0751, 0757]
---

## Summary

Update indexer/loadtest/run.mjs to benchmark the hardened REST and WebSocket endpoints (including /v1/feeds/open-tasks, staking views, and authenticated vs anonymous rate tiers) and refresh indexer/loadtest/BASELINE.json and BASELINE.md as required by the security review release gate.

## Acceptance criteria

- [ ] Extend indexer/loadtest/run.mjs to exercise open-tasks feed, staking/dispute queries, and bounded WebSocket churn
- [ ] Record updated p50/p95/p99 latencies and error rates in indexer/loadtest/BASELINE.json and BASELINE.md
- [ ] Verify indexer/loadtest/run.test.mjs passes cleanly

## Files

- `indexer/loadtest/run.mjs`
- `indexer/loadtest/run.test.mjs`
- `indexer/loadtest/BASELINE.json`
- `indexer/loadtest/BASELINE.md`
