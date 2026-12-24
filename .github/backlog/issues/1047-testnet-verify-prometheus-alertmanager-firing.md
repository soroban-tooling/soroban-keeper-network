---
title: "ops(soak): trigger and verify Prometheus and Alertmanager alert delivery on testnet"
labels: [observability, testing, intermediate]
epic: E35
wave: 10
depends_on: [1046]
---

## Summary

ops/prometheus/alerts.yml defines IndexerIngestionLag, IndexerIngestFailures, IndexerApiErrorRate, KeeperRpcErrors, KeeperBalanceNotGrowing, KeeperRoundsStalled, and CanaryExecutionLate, which must be proven to reach on-call channels. Induce each condition safely in the testnet soak environment and record dated alert-test results.

## Acceptance criteria

- [ ] Every alert rule in ops/prometheus/alerts.yml transitions from Pending to Firing during controlled fault injection
- [ ] Alertmanager delivers formatted notifications with runbook URLs to the configured on-call receiver
- [ ] Dated alert-test evidence table is archived for docs/MAINNET_READINESS.md and docs/OBSERVABILITY.md

## Files

- `ops/prometheus/alerts.yml`
- `ops/prometheus/prometheus.yml`
- `docs/runbooks/ops-alerts.md`
- `docs/OBSERVABILITY.md`
