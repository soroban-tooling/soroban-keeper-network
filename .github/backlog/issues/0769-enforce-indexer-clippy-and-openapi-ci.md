---
title: "chore(tooling): enforce zero clippy warnings and openapi.yaml freshness check for indexer in CI"
labels: [indexer, tooling, good-first-issue]
epic: E26
wave: 7
depends_on: [0751, 0756]
---

## Summary

Promote indexer clippy checks in .github/workflows/ci.yml to catch unused dependencies, dead code like close_with, and stale openapi.yaml early on every pull request.

## Acceptance criteria

- [ ] Run cargo clippy -p keeper-indexer --all-targets -- -D warnings cleanly in CI
- [ ] Verify indexer openapi_is_current test executes as part of the required indexer CI job

## Files

- `.github/workflows/ci.yml`
- `indexer/src/api/mod.rs`
