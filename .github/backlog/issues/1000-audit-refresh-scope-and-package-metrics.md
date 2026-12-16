---
title: "docs(audit): refresh AUDIT_SCOPE.md and AUDIT_PACKAGE.md with post-fix line counts and full contract surface"
labels: [docs, security, contract, intermediate]
epic: E34
wave: 9
depends_on: []
---

## Summary

docs/AUDIT_SCOPE.md still references an older snapshot commit, notes open pull requests from E18/E19, and reports line counts prior to recent registry, governance, treasury, and condition hardening fixes. Recount exact src/**/*.rs source and test lines across all nine contract crates, update pinned review commit placeholders in AUDIT_PACKAGE.md, and reconcile known-issue tables with current code.

## Acceptance criteria

- [ ] docs/AUDIT_SCOPE.md records exact reproducible source and test line counts for keeper-registry, treasury, governance, governance-token, oracle-client, conditions/*, and verifiers/test-support.
- [ ] docs/AUDIT_PACKAGE.md removes stale PR-head placeholders and lists the unified post-fix commit baseline and clean-checkout test commands.
- [ ] GOVERNANCE_AUDIT_SCOPE.md cross-links cleanly with AUDIT_SCOPE.md with zero broken links in scripts/check-md-links.py.

## Files

- `docs/AUDIT_SCOPE.md`
- `docs/AUDIT_PACKAGE.md`
- `docs/GOVERNANCE_AUDIT_SCOPE.md`
