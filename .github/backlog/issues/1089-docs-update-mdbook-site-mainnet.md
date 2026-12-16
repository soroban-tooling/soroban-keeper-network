---
title: "docs(site): update mdBook SUMMARY.md and landing page for v1 mainnet documentation"
labels: [docs, tooling, good-first-issue]
epic: E37
wave: 10
depends_on: [1081, 1088]
---

## Summary

docs/site/src/SUMMARY.md and docs/site/src/index.md organize the published documentation site via docs/site/stage.mjs. Add the mainnet readiness checklist, bug bounty policy, contract verification guide, onboarding guides, and runbooks to the mdBook table of contents and verify the site build.

## Acceptance criteria

- [ ] docs/site/src/SUMMARY.md indexes all new mainnet launch guides, audit references, and docs/runbooks/ pages
- [ ] docs/site/src/index.md reflects v1 mainnet launch status and audited contract suite
- [ ] make docs (and docs/site/build.sh) builds the mdBook site with zero missing-file or broken-link warnings

## Files

- `docs/site/src/SUMMARY.md`
- `docs/site/src/index.md`
- `docs/site/stage.mjs`
- `docs/site/book.toml`
