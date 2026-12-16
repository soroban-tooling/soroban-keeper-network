---
title: "feat(ops): add Grafana dashboard and alerts for contract pause, version drift, and instance TTL"
labels: [observability, enhancement, intermediate]
epic: E32
wave: 9
depends_on: [0945]
---

## Summary

ops/src/contract-monitor.mjs already collects soroban_contract_paused, soroban_contract_version, soroban_contract_task_count, and soroban_contract_instance_ttl_remaining_seconds, yet ops/prometheus/alerts.yml has zero rules and ops/grafana/ has no dashboard visualizing them. Add a dedicated contract-monitor.json Grafana dashboard and Prometheus alerts for unexpected pause state, low instance TTL, and contract version changes.

## Acceptance criteria

- [ ] ops/grafana/contract-monitor.json visualizes pause status, fees accrued, task count rate, contract version, and instance TTL remaining.
- [ ] ops/prometheus/alerts.yml adds ProtocolPaused, ContractInstanceTtlLow, and ContractVersionChanged rules with valid runbook_url anchors.
- [ ] npm run check:metrics --prefix ops and check-stack.mjs pass with the new dashboard and rules.

## Files

- `ops/grafana/contract-monitor.json`
- `ops/prometheus/alerts.yml`
- `ops/src/metrics.mjs`
- `ops/scripts/check-stack.mjs`
