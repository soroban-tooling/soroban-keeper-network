---
title: "feat(ops): add staking, slashing, and execution dispute metrics and anomaly alerts"
labels: [observability, staking, enhancement, intermediate]
epic: E32
wave: 9
depends_on: [0956]
---

## Summary

Mainnet operators need immediate visibility into keeper slashing, raised slash appeals, and execution disputes recorded on KeeperRegistry. Export event-derived counters in the indexer/monitor for keeper_slashed, slash_appeal_raised, and execution_disputed events, and alert on any mainnet slash or dispute spike. Link alerts to clear incident triage instructions.

## Acceptance criteria

- [ ] METRIC_CATALOG defines canonical counters for slash, appeal, and execution dispute events.
- [ ] ops/prometheus/alerts.yml adds KeeperSlashed and ExecutionDisputeSpike rules tested via promtool.
- [ ] docs/runbooks/ops-alerts.md documents verification steps for inspecting SlashRecord and PendingCredit state.

## Files

- `ops/src/metrics.mjs`
- `ops/prometheus/alerts.yml`
- `docs/runbooks/ops-alerts.md`
- `indexer/src/metrics.rs`
