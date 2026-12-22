---
title: "feat(ops): add Prometheus recording rules and multi-window burn-rate alerts for formal SLOs"
labels: [observability, enhancement, advanced]
epic: E32
wave: 9
depends_on: [0950]
---

## Summary

docs/SLO.md defines 30-day rolling targets for API availability (99.9%), API latency (p95 <= 0.5s), ingestion freshness (<= 10 ledgers 99%), and canary execution (<= 60s 99%), but no Prometheus recording rules or error-budget burn-rate alerts enforce them. Create ops/prometheus/slo-rules.yml with fast/slow burn-rate alerts and recording rules wired into prometheus.yml. Test the rules with promtool test rules.

## Acceptance criteria

- [ ] ops/prometheus/slo-rules.yml defines recording rules and multi-window burn-rate alerts aligned 1-to-1 with every target in docs/SLO.md.
- [ ] ops/prometheus/prometheus.yml loads slo-rules.yml alongside alerts.yml and promtool test rules validates burn-rate triggers.
- [ ] docs/SLO.md and docs/OBSERVABILITY_RETROSPECTIVE.md reference the implemented recording rule names and alert thresholds.

## Files

- `ops/prometheus/slo-rules.yml`
- `ops/prometheus/prometheus.yml`
- `docs/SLO.md`
- `docs/OBSERVABILITY_RETROSPECTIVE.md`
