---
title: "docs(ops): complete indexer-lag runbook with recovery procedures and SLO escalation"
labels: [observability, indexer, docs, good-first-issue]
epic: E32
wave: 9
depends_on: [0952]
---

## Summary

docs/runbooks/indexer-lag.md was deferred during E18 until final lag metrics settled and needs full alignment with production Postgres, Soroban RPC retention limits, and docs/SLO.md error-budget policies. Expand the runbook with exact PromQL diagnostics, RPC cursor-gap vs DB lock triage steps, safe backfill/checkpoint recovery commands, and SLO burn-rate escalation triggers.

## Acceptance criteria

- [ ] docs/runbooks/indexer-lag.md documents concrete triage commands for IndexerIngestionLag and IndexerIngestFailures alerts.
- [ ] Recovery steps cover RPC ledger retention window expiry, Postgres connection saturation, and cursor checkpoint inspection.
- [ ] docs/OBSERVABILITY_RETROSPECTIVE.md and ops/prometheus/alerts.yml runbook anchors match the updated section headings.

## Files

- `docs/runbooks/indexer-lag.md`
- `docs/SLO.md`
- `docs/OBSERVABILITY_RETROSPECTIVE.md`
- `ops/prometheus/alerts.yml`
