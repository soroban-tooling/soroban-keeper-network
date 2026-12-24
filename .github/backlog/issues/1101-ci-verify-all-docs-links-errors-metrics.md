---
title: "ci(docs): verify all markdown links, error codes, and observability docs pass"
labels: [docs, tooling, testing, good-first-issue]
epic: E37
wave: 10
depends_on: [1089, 1092, 1093, 1094, 1097, 1098, 1100]
---

## Summary

Run scripts/check-md-links.py, scripts/check-error-docs.sh, and scripts/check-observability-doc.mjs across the entire repository after all post-audit and mainnet documentation updates land. Fix any broken relative links, missing anchors, or mismatched metric/error references.

## Acceptance criteria

- [ ] python3 scripts/check-md-links.py passes with zero broken relative paths or anchor mismatches
- [ ] scripts/check-error-docs.sh and node scripts/check-observability-doc.mjs exit 0
- [ ] docs/site/build.sh builds the complete mdBook documentation site cleanly

## Files

- `scripts/check-md-links.py`
- `scripts/check-error-docs.sh`
- `scripts/check-observability-doc.mjs`
- `docs/CI.md`
