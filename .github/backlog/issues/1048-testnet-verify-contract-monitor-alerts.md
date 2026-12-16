---
title: "ops(soak): verify contract-monitor pause, low-balance, and admin-event alerts"
labels: [observability, security, testing, intermediate]
epic: E35
wave: 10
depends_on: [1046]
---

## Summary

ops/contract-monitor/index.mjs watches on-chain pause state, keeper XLM balances, and unexpected administrative events. Trigger pause, fee update, and low-balance thresholds on Stellar Testnet and confirm ops/contract-monitor emits alerts reaching on-call within SLO.

## Acceptance criteria

- [ ] Contract-monitor detects and alerts on pause, set_fee_bps, transfer_admin, and low keeper XLM balance within one poll cycle
- [ ] ops/test/contract-monitor.test.mjs and ops/test/canary.test.mjs pass with updated alert assertions
- [ ] Dated test verification log is linked from docs/MAINNET_READINESS.md

## Files

- `ops/contract-monitor/index.mjs`
- `ops/src/contract-monitor.mjs`
- `docs/runbooks/keeper-unfunded.md`
- `docs/OBSERVABILITY.md`
