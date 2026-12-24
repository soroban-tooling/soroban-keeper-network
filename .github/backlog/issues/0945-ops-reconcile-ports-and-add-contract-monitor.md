---
title: "fix(ops): reconcile metrics ports and add contract-monitor target to Prometheus and compose"
labels: [observability, bug, tooling, good-first-issue]
epic: E32
wave: 9
depends_on: []
---

## Summary

ops/docker-compose.yml defaults PROM_KEEPER_TARGET and PROM_CANARY_TARGET to mismatched ports compared to the default listener ports in examples/keeper-bot-v2 and ops/canary/index.mjs, and ops/contract-monitor/index.mjs is completely missing from ops/prometheus/prometheus.yml and docker-compose.yml. Standardize default ports across entrypoints, Compose templates, and documentation, and wire __CONTRACT_MONITOR_TARGET__ into Prometheus scraping.

## Acceptance criteria

- [ ] Default ports match consistently across ops/docker-compose.yml, ops/prometheus/prometheus.yml, ops/canary/index.mjs, ops/contract-monitor/index.mjs, and docs/OBSERVABILITY.md.
- [ ] prometheus.yml defines a contract-monitor scrape job substituted from PROM_CONTRACT_MONITOR_TARGET in docker-compose.yml.
- [ ] node ops/scripts/check-stack.mjs passes and Prometheus configuration validation reports zero syntax or target errors.

## Files

- `ops/docker-compose.yml`
- `ops/prometheus/prometheus.yml`
- `ops/canary/index.mjs`
- `ops/contract-monitor/index.mjs`
- `docs/OBSERVABILITY.md`
