---
title: "feat(ops): add multi-contract TTL monitoring for treasury, governance, token, and conditions"
labels: [observability, enhancement, intermediate]
epic: E32
wave: 9
depends_on: [0956]
---

## Summary

ops/src/contract-monitor.mjs only tracks instance TTL for a single REGISTRY_CONTRACT_ID, leaving deployed Treasury, Governance, KPRS Token, OracleClient, and Condition contracts unmonitored against Soroban state archival. Support an array of labeled contracts (MONITOR_CONTRACTS or explicit env IDs) and inspect both ContractInstance and ContractCode ledger entry TTLs via instanceTtlRemainingSeconds.

## Acceptance criteria

- [ ] contract-monitor tracks remaining instance and WASM code TTL seconds across registry, treasury, governance, token, and configured condition/verifier contracts.
- [ ] Metrics carry contract_id and role labels without unbounded cardinality.
- [ ] Unit tests verify multi-contract TTL sampling and alert evaluation when any single contract approaches expiry.

## Files

- `ops/src/contract-monitor.mjs`
- `ops/contract-monitor/index.mjs`
- `ops/src/rpc.mjs`
- `ops/prometheus/alerts.yml`
