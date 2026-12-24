---
title: "feat(ops): add Grafana dashboards for Treasury, Governance, and SLO error budget burn"
labels: [observability, enhancement, intermediate]
epic: E32
wave: 9
depends_on: [0952, 0957, 0958]
---

## Summary

ops/grafana/ currently contains only indexer.json and keeper-bot-v2.json, leaving operators without visual panels for Treasury fee flows, Governance proposals/timelocks, or 30-day SLO error-budget remaining percentages. Add treasury.json, governance.json, and slo-overview.json dashboards provisioned automatically under ops/grafana/provisioning/dashboards/.

## Acceptance criteria

- [ ] All three new Grafana JSON dashboards validate against METRIC_CATALOG and SLO recording rule names.
- [ ] slo-overview.json displays remaining 30-day error budget percentage and burn rate for each objective in docs/SLO.md.
- [ ] ops/scripts/check-stack.mjs includes the new dashboard files in its prerequisite check.

## Files

- `ops/grafana/treasury.json`
- `ops/grafana/governance.json`
- `ops/grafana/slo-overview.json`
- `ops/scripts/check-stack.mjs`
