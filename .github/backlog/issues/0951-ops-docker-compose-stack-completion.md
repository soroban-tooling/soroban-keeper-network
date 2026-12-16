---
title: "feat(ops): harden Docker Compose observability stack with persistent volumes, healthchecks, and profiles"
labels: [observability, tooling, enhancement, intermediate]
epic: E32
wave: 9
depends_on: [0945, 0948]
---

## Summary

Deliver the remaining deferred E18 Docker Compose observability stack hardening in ops/docker-compose.yml: Prometheus and Grafana lack persistent data volumes, healthchecks, restart policies, and optional compose profiles to launch canary and contract-monitor containers directly. Add named volumes, container healthchecks, datasource provisioning verification, and optional services profile.

## Acceptance criteria

- [ ] ops/docker-compose.yml includes named volumes for Prometheus TSDB, Grafana state, and Alertmanager data plus container healthchecks.
- [ ] Datasource and dashboard provisioning files in ops/grafana/provisioning/ resolve cleanly on a fresh docker compose up.
- [ ] ops/scripts/check-stack.mjs validates all required files, provisioning configs, and compose syntax.

## Files

- `ops/docker-compose.yml`
- `ops/scripts/check-stack.mjs`
- `ops/grafana/provisioning/datasources/prometheus.yml`
- `docs/OBSERVABILITY_RETROSPECTIVE.md`
