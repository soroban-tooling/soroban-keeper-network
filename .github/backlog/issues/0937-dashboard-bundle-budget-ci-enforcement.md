---
title: "perf(dashboard): enforce bundle size budget exit codes in CI and keep new routes code-split"
labels: [dashboard, performance, tooling, good-first-issue]
epic: E31
wave: 8
depends_on: [0925, 0927]
---

## Summary

apps/dashboard/scripts/report-bundle-size.mjs logs PASS or EXCEEDED against BUDGET_TOTAL_GZIP and BUDGET_EXPLORER_GZIP, yet never exits with a non-zero status code when budgets are breached. Add a --enforce flag (enabled in CI) that fails the build if budgets or regression thresholds are exceeded, and verify new Governance and Staking chunks remain lazy-loaded outside index.js.

## Acceptance criteria

- [ ] report-bundle-size.mjs exits non-zero when --enforce is passed and either BUDGET_TOTAL_GZIP or BUDGET_EXPLORER_GZIP is exceeded.
- [ ] apps/dashboard/vite.config.ts keeps initial Task Explorer index.js chunk under 25 kB gzipped after adding Staking and Governance pages.
- [ ] bundle-size-baseline.json is refreshed and verified in .github/workflows/ci.yml.

## Files

- `apps/dashboard/scripts/report-bundle-size.mjs`
- `apps/dashboard/vite.config.ts`
- `apps/dashboard/bundle-size-baseline.json`
- `.github/workflows/ci.yml`
