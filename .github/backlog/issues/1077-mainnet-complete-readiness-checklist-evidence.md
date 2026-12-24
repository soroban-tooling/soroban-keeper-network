---
title: "ops(mainnet): complete and verify every evidence link in MAINNET_READINESS.md"
labels: [security, docs, intermediate]
epic: E36
wave: 10
depends_on: [1069, 1075, 1076]
---

## Summary

Audit every checkbox across Contract Assurance, Administrative Control, Operations & Monitoring, and Runbooks & Incident Response in docs/MAINNET_READINESS.md. Replace unchecked boxes with verified checkmarks only when every linked transaction, report, configuration snapshot, and rehearsal record resolves immutably.

## Acceptance criteria

- [ ] Every prerequisite item in docs/MAINNET_READINESS.md is checked off with a valid, immutable evidence link
- [ ] Zero repository-only policy assertions are cited without corresponding operational or on-chain proof
- [ ] scripts/check-md-links.py verifies all internal and anchor references in docs/MAINNET_READINESS.md

## Files

- `docs/MAINNET_READINESS.md`
