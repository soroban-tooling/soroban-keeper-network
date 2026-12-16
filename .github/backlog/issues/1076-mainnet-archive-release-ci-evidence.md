---
title: "ops(mainnet): verify all CI gates on release commit and archive immutable run evidence"
labels: [tooling, testing, docs, good-first-issue]
epic: E36
wave: 10
depends_on: [1070]
---

## Summary

docs/MAINNET_READINESS.md requires immutable CI evidence confirming that fuzz smoke, unit, integration, and Rust/TS SDK compatibility suites pass on the exact mainnet release commit. Trigger and archive the full CI workflow run for the release tag.

## Acceptance criteria

- [ ] All required and advisory CI jobs pass green on the exact mainnet release commit SHA
- [ ] Immutable CI run URLs and artifact digests are archived and linked from docs/MAINNET_READINESS.md
- [ ] scripts/check-error-docs.sh, scripts/check-md-links.py, and scripts/check-observability-doc.mjs pass with zero warnings

## Files

- `docs/CI.md`
- `docs/MAINNET_READINESS.md`
