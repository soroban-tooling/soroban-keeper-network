---
title: "docs(dashboard): update dashboard operator guide and security review for mainnet deployment"
labels: [dashboard, docs, security, good-first-issue]
epic: E31
wave: 8
depends_on: [0929, 0930]
---

## Summary

docs/DASHBOARD.md and docs/DASHBOARD_SECURITY_REVIEW.md predate runtime /config.json configuration, Staking/Governance pages, and updated CSP connect-src rules. Update both documents with complete mainnet hosting checklists, required environment variables, Freighter network verification steps, and SRI/CSP verification commands.

## Acceptance criteria

- [ ] docs/DASHBOARD.md documents all VITE_* and runtime config.json keys including governance and treasury contract IDs.
- [ ] docs/DASHBOARD_SECURITY_REVIEW.md records the updated CSP rules, SRI checks, and removal of synthetic fallback data.
- [ ] scripts/check-md-links.py passes with zero broken links across updated dashboard documentation.

## Files

- `docs/DASHBOARD.md`
- `docs/DASHBOARD_SECURITY_REVIEW.md`
- `docs/DASHBOARD_DESIGN.md`
