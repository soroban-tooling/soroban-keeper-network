---
title: "ops(drill): execute and document stalled indexer and pruned ledger recovery drill"
labels: [indexer, observability, docs, advanced]
epic: E35
wave: 10
depends_on: [1026]
---

## Summary

docs/MAINNET_READINESS.md mandates a testnet drill for a stalled indexer falling behind the Soroban RPC ledger retention window. Deliberately halt the testnet indexer, advance ledgers past simulated RPC retention, execute snapshot restore plus backfill recovery per docs/runbooks/indexer-lag.md, and document observations.

## Acceptance criteria

- [ ] incidents/drills/stalled-indexer-recovery.md captures alert firing latency, recovery steps, and measured sync duration
- [ ] Recovered indexer exhibits zero missing or duplicated task/staking/admin events across the gap window
- [ ] Follow-up improvements to indexer/src/backfill.rs or docs/runbooks/indexer-lag.md are recorded

## Files

- `incidents/drills/stalled-indexer-recovery.md`
- `docs/runbooks/indexer-lag.md`
- `indexer/src/backfill.rs`
