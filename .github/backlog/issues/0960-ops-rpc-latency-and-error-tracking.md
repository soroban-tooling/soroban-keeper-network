---
title: "feat(ops): instrument Soroban RPC p95 latency and error rates across ops and keeper-bot-v2"
labels: [observability, performance, enhancement, intermediate]
epic: E32
wave: 9
depends_on: [0944]
---

## Summary

docs/runbooks/rpc-outage.md handles RPC failures, yet ops monitors record no RPC request latency histogram and keeper-bot-v2 only counts coarse rpc_errors_total. Instrument RPC calls in ops/src/rpc.mjs and keeper-bot-v2 with per-method latency samples and HTTP/RPC error-class counters, adding RpcHighLatency and RpcOutageDetected alerts. Visualize RPC health on the keeper and contract Grafana dashboards.

## Acceptance criteria

- [ ] ops/src/metrics.mjs catalogs RPC request duration and error counters by method and status/error_type.
- [ ] ops/prometheus/alerts.yml fires RpcHighLatency on sustained p95 degradation and RpcOutageDetected on elevated error ratios.
- [ ] Unit tests validate histogram/counter updates on simulated RPC timeouts and 429 responses.

## Files

- `ops/src/rpc.mjs`
- `ops/src/metrics.mjs`
- `ops/prometheus/alerts.yml`
- `examples/keeper-bot-v2/src/metrics.ts`
