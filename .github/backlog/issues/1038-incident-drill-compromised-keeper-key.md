---
title: "ops(drill): execute and document compromised keeper key incident drill on testnet"
labels: [security, observability, docs, advanced]
epic: E35
wave: 10
depends_on: [1034]
---

## Summary

docs/MAINNET_READINESS.md requires a dated testnet exercise covering a compromised keeper signing key. Simulate key exposure for an active staked testnet keeper: detect unauthorized claims, pause or slash if needed, drain/rotate keeper keys, document exact timestamps, and record follow-up gaps.

## Acceptance criteria

- [ ] incidents/drills/compromised-keeper-key.md records full T+0 timeline, containment commands, and post-drill state
- [ ] Operator verifies unbonded stake and accumulated rewards are safely migrated or protected without collateral damage
- [ ] Every identified procedural or tooling gap is logged in incidents/DRILL_SUMMARY.md

## Files

- `incidents/drills/compromised-keeper-key.md`
- `incidents/DRILL_SUMMARY.md`
- `docs/INCIDENT_RESPONSE.md`
