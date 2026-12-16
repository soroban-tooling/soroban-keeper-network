---
title: "docs(ops): document mainnet runbooks for Treasury sweep, Governance emergency, and Canary failure"
labels: [observability, docs, good-first-issue]
epic: E32
wave: 9
depends_on: [0957, 0958, 0959, 0960]
---

## Summary

Every new alert rule added for Treasury sweeps, Governance/admin events, contract TTLs, slashing, RPC latency, and Canary liveness needs a matching anchor in docs/runbooks/ops-alerts.md. Expand docs/runbooks/ops-alerts.md and docs/runbooks/contract-paused.md with exact skn/stellar CLI verification commands, triage decision trees, and multisig escalation paths.

## Acceptance criteria

- [ ] Every runbook_url in ops/prometheus/alerts.yml resolves to a real heading in docs/runbooks/.
- [ ] Each runbook section lists exact symptoms, impact, read-only verification commands, and safe remediation steps.
- [ ] scripts/check-md-links.py passes across all runbook files.

## Files

- `docs/runbooks/ops-alerts.md`
- `docs/runbooks/contract-paused.md`
- `docs/runbooks/rpc-outage.md`
- `ops/prometheus/alerts.yml`
