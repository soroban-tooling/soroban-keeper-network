---
title: "feat(ops): add Alertmanager service and PagerDuty/Slack/webhook routing to observability stack"
labels: [observability, enhancement, tooling, intermediate]
epic: E32
wave: 9
depends_on: [0945, 0947]
---

## Summary

ops/prometheus/alerts.yml evaluates alert rules, yet ops/docker-compose.yml and ops/prometheus/prometheus.yml have no Alertmanager service or notification routing configured. Add prom/alertmanager to ops/docker-compose.yml, configure alerting.alertmanagers in prometheus.yml, and author ops/alertmanager/alertmanager.yml with severity-based routing to PagerDuty (critical), Slack/webhook (warning), and inhibit rules.

## Acceptance criteria

- [ ] ops/docker-compose.yml runs Alertmanager with healthcheck and persistent volume alongside Prometheus and Grafana.
- [ ] ops/alertmanager/alertmanager.yml passes amtool check-config with separate receivers for critical vs warning severity and externalized secret env/file references.
- [ ] ops/prometheus/prometheus.yml points alerting.alertmanagers at the Alertmanager service.

## Files

- `ops/docker-compose.yml`
- `ops/prometheus/prometheus.yml`
- `ops/alertmanager/alertmanager.yml`
- `ops/scripts/check-stack.mjs`
