---
title: "docs(mainnet): update docs/DASHBOARD.md and regenerate docs/CLI.md for v1"
labels: [docs, dashboard, cli, good-first-issue]
epic: E37
wave: 10
depends_on: [1074, 1080]
---

## Summary

Ensure operator-facing dashboard and CLI reference docs match the v1 mainnet release. Update docs/DASHBOARD.md with mainnet URL, CSP verification details, and Freighter signing notes, and regenerate docs/CLI.md from packages/cli help output.

## Acceptance criteria

- [ ] docs/CLI.md is cleanly regenerated from packages/cli with zero manual drift and documents --confirm-mainnet flags
- [ ] docs/DASHBOARD.md reflects mainnet deployment URLs, indexer integration, and CSP protections
- [ ] Both pages pass markdown link and lint verification

## Files

- `docs/DASHBOARD.md`
- `docs/CLI.md`
- `packages/cli/src/help.ts`
