---
title: "docs(mainnet): update README.md and docs/GETTING_STARTED.md for v1 mainnet"
labels: [docs, good-first-issue]
epic: E37
wave: 10
depends_on: [1080]
---

## Summary

README.md and docs/GETTING_STARTED.md serve as the primary entry points for external developers evaluating the protocol. Refresh both files for v1 mainnet readiness, linking the final audit report, mainnet deployments, verified quickstart commands, and removal of outdated pre-launch caveats.

## Acceptance criteria

- [ ] README.md highlights v1 mainnet status, audited v7 architecture, and direct links to docs/DEPLOYMENTS.md and docs/AUDIT_SCOPE.md
- [ ] docs/GETTING_STARTED.md quickstart steps are re-verified end-to-end against current CLI/SDK v7 signatures
- [ ] All internal markdown links and anchor references pass scripts/check-md-links.py

## Files

- `README.md`
- `docs/GETTING_STARTED.md`
