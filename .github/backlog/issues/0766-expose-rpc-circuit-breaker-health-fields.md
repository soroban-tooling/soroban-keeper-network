---
title: "feat(indexer): expose RPC endpoint health, circuit-breaker state, and gap metadata on /v1/health"
labels: [indexer, observability, enhancement, good-first-issue]
epic: E26
wave: 7
depends_on: [0730, 0732]
---

## Summary

Extend HealthResponse in indexer/src/api/types.rs and rest::health to report active RPC endpoint status, circuit-breaker state, and any detected pruned-ledger gap without leaking RPC credentials. Operators and dashboards can then distinguish an RPC outage from a database stall immediately.

## Acceptance criteria

- [ ] Add rpc_healthy, active_rpc_endpoint (redacted), and pruned_gap_detected fields to HealthResponse
- [ ] Update OpenAPI schema and indexer/tests/queries.rs health assertions
- [ ] Verify redact_url ensures no RPC API keys or query tokens appear in /v1/health responses

## Files

- `indexer/src/api/types.rs`
- `indexer/src/api/rest.rs`
- `indexer/src/progress.rs`
