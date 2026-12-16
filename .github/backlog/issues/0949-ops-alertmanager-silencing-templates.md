---
title: "feat(ops): add Alertmanager alert-silencing templates and planned maintenance helper"
labels: [observability, tooling, docs, good-first-issue]
epic: E32
wave: 9
depends_on: [0948]
---

## Summary

During planned contract pauses or upgrades, critical alerts like ProtocolPaused or KeeperRoundsStalled will page on-call engineers unless temporary silences are created consistently. Add reusable silence matcher templates and an ops/scripts/silence-alert.mjs helper wrapping Alertmanager /api/v2/silences with required duration, author, and incident/upgrade comment metadata. Document silencing policy in docs/runbooks/ops-alerts.md.

## Acceptance criteria

- [ ] Predefined matcher presets cover planned pause, contract upgrade, and RPC maintenance windows without silencing unrelated alerts.
- [ ] ops/scripts/silence-alert.mjs validates duration bounds and requires an operator comment before posting to Alertmanager.
- [ ] docs/runbooks/ops-alerts.md documents exact commands for creating and expiring planned maintenance silences.

## Files

- `ops/alertmanager/alertmanager.yml`
- `ops/scripts/silence-alert.mjs`
- `docs/runbooks/ops-alerts.md`
