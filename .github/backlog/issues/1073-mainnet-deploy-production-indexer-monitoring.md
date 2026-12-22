---
title: "ops(mainnet): deploy production mainnet indexer, contract-monitor, and alert stack"
labels: [indexer, observability, security, advanced]
epic: E36
wave: 10
depends_on: [1071]
---

## Summary

Stand up the production Stellar Mainnet indexer, ops/contract-monitor, ops/canary, and Prometheus/Alertmanager/Grafana monitoring stack pointing to the live mainnet contract IDs. Enforce authenticated /metrics endpoints, API-key rate limits, reverse-proxy WebSocket bounds, and automated database backups.

## Acceptance criteria

- [ ] Mainnet indexer syncs from deployment ledger with zero lag and passes /v1/health and rate-limit checks
- [ ] Prometheus scrapes authenticated metrics endpoints and Alertmanager routes live alerts to the production on-call rota
- [ ] Automated encrypted backups of indexer state run on schedule matching tested RPO/RTO targets

## Files

- `ops/docker-compose.yml`
- `ops/prometheus/prometheus.yml`
- `docs/INDEXER_DEPLOYMENT.md`
- `docs/MAINNET_READINESS.md`
