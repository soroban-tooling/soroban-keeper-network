---
title: "feat(ops): monitor keeper-bot-v2 native XLM fee balance and add KeeperFeeBalanceLow alert"
labels: [observability, keeper-bot, enhancement, good-first-issue]
epic: E32
wave: 9
depends_on: []
---

## Summary

KeeperBalanceNotGrowing monitors earned reward balance in KeeperRegistry, but a keeper can have high contract rewards while running out of native XLM in its Stellar account to pay Soroban transaction fees. Export a native fee-balance gauge from keeper-bot-v2 (or contract-monitor watch addresses) and add a KeeperFeeBalanceLow alert linked to docs/runbooks/keeper-unfunded.md.

## Acceptance criteria

- [ ] Native XLM balance for configured keeper signer addresses is exported in stroops without leaking secret keys.
- [ ] ops/prometheus/alerts.yml alerts via KeeperFeeBalanceLow when native XLM falls below configurable reserve + fee threshold.
- [ ] docs/runbooks/keeper-unfunded.md documents both native XLM top-up and registry reward withdrawal remediation.

## Files

- `examples/keeper-bot-v2/src/metrics.ts`
- `ops/src/metrics.mjs`
- `ops/prometheus/alerts.yml`
- `docs/runbooks/keeper-unfunded.md`
