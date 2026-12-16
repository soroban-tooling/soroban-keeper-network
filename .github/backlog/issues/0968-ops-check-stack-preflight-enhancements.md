---
title: "feat(ops): upgrade check-stack.mjs to validate Alertmanager, SLO rules, and compose config"
labels: [observability, testing, tooling, good-first-issue]
epic: E32
wave: 9
depends_on: [0948, 0952, 0966]
---

## Summary

ops/scripts/check-stack.mjs currently checks only five static file paths and does not verify Alertmanager config, SLO rules, new dashboards, or compose environment requirements. Upgrade check-stack.mjs to check all required stack files, optionally invoke docker compose config / promtool / amtool when installed, and add unit tests in ops/test/.

## Acceptance criteria

- [ ] check-stack.mjs verifies presence of alertmanager.yml, slo-rules.yml, and all five Grafana dashboards.
- [ ] When --strict is passed, check-stack.mjs validates non-empty required credentials and Compose/Prometheus config syntax.
- [ ] Unit tests cover missing-file failure reporting and clean exit 0 on complete layouts.

## Files

- `ops/scripts/check-stack.mjs`
- `ops/docker-compose.yml`
- `ops/test/check-stack.test.mjs`
