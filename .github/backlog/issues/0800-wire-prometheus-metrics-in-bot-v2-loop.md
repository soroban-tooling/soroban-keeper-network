---
title: "feat(bot-v2): wire live Prometheus counters and gauges across loop, tx pool, and withdrawals"
labels: [keeper-bot, observability, good-first-issue]
epic: E27
wave: 7
depends_on: [0782, 0791]
---

## Summary

Ensure MetricsCollector in examples/keeper-bot-v2/src/metrics.ts receives accurate live counts for evaluations, claims, executions, lost claim races, condition skips, spend ceiling hits, tx retries, and withdrawals from the TypeScript runtime.

## Acceptance criteria

- [ ] Wire MetricsCollector calls throughout src/loop.ts, src/tx_pool.ts, and src/withdrawal.ts
- [ ] Preserve exact metric family names verified by test/metricsNames.test.ts and docs/OBSERVABILITY.md
- [ ] Verify /metrics endpoint outputs populated counters after a simulated round in test/metrics.test.ts

## Files

- `examples/keeper-bot-v2/src/metrics.ts`
- `examples/keeper-bot-v2/src/loop.ts`
- `examples/keeper-bot-v2/test/metricsNames.test.ts`
