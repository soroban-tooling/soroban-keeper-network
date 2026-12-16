---
title: "feat(ops): monitor Treasury balances, accrued fee backlog, and distribution anomalies"
labels: [observability, enhancement, intermediate]
epic: E32
wave: 9
depends_on: [0956]
---

## Summary

On mainnet, protocol fees accrue in KeeperRegistry until swept to the Treasury contract and distributed pro-rata, but no monitor currently tracks Treasury pause status, totalDistributed velocity, or stalled fee sweeps. Extend ops/src/contract-monitor.mjs with optional TREASURY_CONTRACT_ID polling via TreasuryClient, register treasury metrics in ops/src/metrics.mjs, and add alerts for high unswept fees or paused treasury.

## Acceptance criteria

- [ ] contract-monitor polls TreasuryClient.isPaused and totalDistributed when TREASURY_CONTRACT_ID is set without requiring any signer.
- [ ] ops/prometheus/alerts.yml alerts when soroban_contract_fees_accrued_stroops remains unswept above threshold or Treasury is paused.
- [ ] Unit tests in ops/test/contract-monitor.test.mjs verify treasury metric emission and graceful omission when TREASURY_CONTRACT_ID is unset.

## Files

- `ops/src/contract-monitor.mjs`
- `ops/contract-monitor/index.mjs`
- `ops/src/metrics.mjs`
- `ops/prometheus/alerts.yml`
