---
title: "feat(ops): monitor Governance proposals, timelocks, and unexpected admin privilege events"
labels: [observability, security, enhancement, advanced]
epic: E32
wave: 9
depends_on: [0956]
---

## Summary

Unexpected admin_transferred, contract_upgraded, or unannounced governance proposals queued for timelock execution represent critical mainnet security events. Extend contract-monitor and indexer metric exporters to track active governance proposal counts, queued timelock deadlines, and admin-mutation event counters. Add critical Prometheus alerts whenever admin addresses change or queued proposals approach execution.

## Acceptance criteria

- [ ] Monitor exports metrics for active/queued governance proposals and admin mutation events from GovernanceClient or indexer events.
- [ ] ops/prometheus/alerts.yml defines critical alerts for UnexpectedAdminChange, UnexpectedContractUpgrade, and GovernanceProposalQueued.
- [ ] Alert tests verify immediate firing on admin change or upgrade event increments.

## Files

- `ops/src/contract-monitor.mjs`
- `ops/src/metrics.mjs`
- `ops/prometheus/alerts.yml`
- `ops/prometheus/alerts.test.yml`
