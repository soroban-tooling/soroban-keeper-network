---
title: "docs(runbooks): review and sign off indexer-lag, rpc-outage, and keeper-unfunded runbooks"
labels: [docs, observability, indexer, intermediate]
epic: E37
wave: 10
depends_on: [1039, 1040, 1048]
---

## Summary

Update docs/runbooks/indexer-lag.md, docs/runbooks/rpc-outage.md, and docs/runbooks/keeper-unfunded.md using empirical timings and commands validated during the testnet chaos drills. Confirm failover URLs, top-up alert thresholds, and backfill steps are ready for production on-call use.

## Acceptance criteria

- [ ] Each of the three runbooks incorporates exact recovery commands and expected timings verified during testnet drills
- [ ] docs/runbooks/keeper-unfunded.md specifies minimum XLM gas reserve thresholds for mainnet keeper operators
- [ ] All three runbooks carry reviewer sign-off and revision links for docs/MAINNET_READINESS.md

## Files

- `docs/runbooks/indexer-lag.md`
- `docs/runbooks/rpc-outage.md`
- `docs/runbooks/keeper-unfunded.md`
