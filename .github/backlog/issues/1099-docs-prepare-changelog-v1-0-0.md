---
title: "docs(release): prepare CHANGELOG.md v1.0.0 release notes and SDK changelog sync"
labels: [docs, tooling, good-first-issue]
epic: E37
wave: 10
depends_on: [1083, 1096]
---

## Summary

CHANGELOG.md currently holds accumulated entries under [Unreleased] while packages/sdk-ts/CHANGELOG.md tracks SDK changes separately. Consolidate the audit, fuzzing, governance, treasury, v7 registry, and mainnet release changes into a clean [1.0.0] section and verify scripts/extract-changelog-section.sh.

## Acceptance criteria

- [ ] CHANGELOG.md and packages/sdk-ts/CHANGELOG.md contain complete, accurate [1.0.0] release entries with release date
- [ ] scripts/extract-changelog-section.sh cleanly extracts the 1.0.0 release body for GitHub Releases
- [ ] All breaking and additive ABI notes match docs/CONTRACT_MIGRATIONS.md

## Files

- `CHANGELOG.md`
- `packages/sdk-ts/CHANGELOG.md`
- `scripts/extract-changelog-section.sh`
