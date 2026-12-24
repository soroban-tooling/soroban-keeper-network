---
title: "docs(runbooks): author and sign off indexer-recovery and emergency-unpause runbooks"
labels: [docs, indexer, observability, intermediate]
epic: E37
wave: 10
depends_on: [1044, 1090]
---

## Summary

Author dedicated disaster-recovery and unpause runbooks in docs/runbooks/indexer-recovery.md and docs/runbooks/emergency-unpause.md to complement the existing lag and pause guides. Ground the recovery steps in the measured RPO/RTO backup restore test and post-incident unpause verification checks.

## Acceptance criteria

- [ ] docs/runbooks/indexer-recovery.md documents full database restoration from snapshot, schema validation, and cursor catch-up
- [ ] docs/runbooks/emergency-unpause.md defines mandatory pre-unpause health checks across contracts, keepers, oracles, and indexers
- [ ] Both runbooks are signed off and linked from docs/MAINNET_READINESS.md and docs/site/src/SUMMARY.md

## Files

- `docs/runbooks/indexer-recovery.md`
- `docs/runbooks/emergency-unpause.md`
- `docs/MAINNET_READINESS.md`
