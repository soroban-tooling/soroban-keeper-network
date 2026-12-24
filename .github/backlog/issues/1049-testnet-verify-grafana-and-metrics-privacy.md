---
title: "ops(soak): verify Grafana dashboards and metrics endpoint privacy during soak"
labels: [observability, security, good-first-issue]
epic: E35
wave: 10
depends_on: [1046]
---

## Summary

ops/grafana/indexer.json and ops/grafana/keeper-bot-v2.json visualize network throughput while ops/scripts/check-metrics.mjs enforces telemetry invariants. Validate live Grafana panels during the testnet soak and audit /metrics responses to confirm private binding and zero secret or raw-calldata exposure.

## Acceptance criteria

- [ ] All panels in ops/grafana/indexer.json and ops/grafana/keeper-bot-v2.json populate with live soak data without query errors
- [ ] ops/scripts/check-metrics.mjs and ops/scripts/check-stack.mjs pass against the live testnet soak stack
- [ ] Scraped /metrics payloads contain zero private keys, RPC credentials, or raw task calldata

## Files

- `ops/grafana/indexer.json`
- `ops/grafana/keeper-bot-v2.json`
- `ops/scripts/check-metrics.mjs`
- `ops/scripts/check-stack.mjs`
