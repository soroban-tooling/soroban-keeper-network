---
title: "docs(runbooks): review and sign off contract-paused and ops-alerts runbooks"
labels: [docs, observability, security, intermediate]
epic: E37
wave: 10
depends_on: [1042, 1047]
---

## Summary

Incorporate lessons learned from the testnet multisig pause drill and Alertmanager verification tests into docs/runbooks/contract-paused.md and docs/runbooks/ops-alerts.md. Ensure every escalation threshold, multisig command, and verification query is accurate for mainnet and record reviewer sign-off.

## Acceptance criteria

- [ ] docs/runbooks/contract-paused.md reflects multisig pause/unpause workflows and v7 allowed-while-paused operations
- [ ] docs/runbooks/ops-alerts.md covers every alert rule in ops/prometheus/alerts.yml and ops/contract-monitor/
- [ ] Both runbooks include dated review metadata and approver sign-off linked from docs/MAINNET_READINESS.md

## Files

- `docs/runbooks/contract-paused.md`
- `docs/runbooks/ops-alerts.md`
- `ops/prometheus/alerts.yml`
