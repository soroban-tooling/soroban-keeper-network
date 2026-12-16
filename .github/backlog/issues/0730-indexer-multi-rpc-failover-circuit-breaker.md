---
title: "feat(indexer): implement multi-RPC endpoint failover and circuit breaker in HttpClient"
labels: [indexer, enhancement, performance, advanced]
epic: E26
wave: 7
depends_on: [0729]
---

## Summary

Support a prioritized list of Soroban RPC endpoints in Config and HttpClient with an automatic per-endpoint circuit breaker. When the primary RPC trips consecutive failure thresholds, requests fail over to healthy secondary endpoints and probe the primary after cooldown.

## Acceptance criteria

- [ ] Support comma-separated INDEXER_RPC_URLS fallback list alongside single INDEXER_RPC_URL in Config
- [ ] Implement circuit-breaker open/half-open/closed states per RPC URL without leaking secret query tokens in logs via redact_url
- [ ] Tests validate automatic failover to secondary RPC when primary fails repeatedly and recovery once healthy

## Files

- `indexer/src/rpc.rs`
- `indexer/src/config.rs`
- `indexer/src/main.rs`
