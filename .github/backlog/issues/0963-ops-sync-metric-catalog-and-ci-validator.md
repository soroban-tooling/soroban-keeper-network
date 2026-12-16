---
title: "feat(ops): sync METRIC_CATALOG and check-metrics validator across all dashboards, alerts, and docs"
labels: [observability, testing, tooling, intermediate]
epic: E32
wave: 9
depends_on: [0952, 0957, 0958, 0959, 0960]
---

## Summary

ops/scripts/check-metrics.mjs and scripts/check-observability-doc.mjs verify metric names between METRIC_CATALOG, alerts.yml, dashboards, and docs/OBSERVABILITY.md, but need extension to cover slo-rules.yml and all newly added treasury, governance, RPC, and round-timestamp metrics. Extend both validators so renamed or undocumented metrics fail CI immediately.

## Acceptance criteria

- [ ] ops/scripts/check-metrics.mjs validates alerts.yml, slo-rules.yml, and every JSON file in ops/grafana/ against METRIC_CATALOG.
- [ ] scripts/check-observability-doc.mjs verifies docs/OBSERVABILITY.md documents every metric in ALL_METRICS.
- [ ] CI runs both checks and fails if any uncatalogued metric name is introduced.

## Files

- `ops/src/metrics.mjs`
- `ops/scripts/check-metrics.mjs`
- `scripts/check-observability-doc.mjs`
- `docs/OBSERVABILITY.md`
