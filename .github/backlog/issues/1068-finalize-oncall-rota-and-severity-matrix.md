---
title: "ops(incident): finalize production on-call rota, escalation paths, and approvers"
labels: [security, observability, docs, intermediate]
epic: E36
wave: 10
depends_on: [1043, 1067]
---

## Summary

docs/INCIDENT_RESPONSE.md currently holds placeholder contact lines and docs/ACCESS_CONTROL_MATRIX.md needs final mainnet signer mappings. Assign primary and secondary on-call rotations, define escalation timers per severity tier, and name authorized multisig approvers for pause, unpause, upgrade, fee change, and sweep.

## Acceptance criteria

- [ ] docs/INCIDENT_RESPONSE.md replaces all emergency contact placeholders with active rotation schedules and escalation channels
- [ ] docs/ACCESS_CONTROL_MATRIX.md binds every privileged entry point to named multisig approvers and quorum thresholds
- [ ] Both documents are linked as verified evidence in docs/MAINNET_READINESS.md

## Files

- `docs/INCIDENT_RESPONSE.md`
- `docs/ACCESS_CONTROL_MATRIX.md`
- `docs/MAINNET_READINESS.md`
