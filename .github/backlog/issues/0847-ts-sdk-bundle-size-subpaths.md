---
title: "chore(sdk-ts): update report-bundle-size.mjs to track core, react, governance, and treasury subpaths"
labels: [ts-sdk, tooling, performance, good-first-issue]
epic: E28
wave: 8
depends_on: [0843]
---

## Summary

packages/sdk-ts/scripts/report-bundle-size.mjs currently measures only dist/index.js and contains an outdated comment stating React hooks do not exist. Update the script and bundle-size-baseline.json to bundle and report minified + gzipped sizes for core, react, governance, and treasury entry points while keeping react and @stellar/stellar-sdk external.

## Acceptance criteria

- [ ] report-bundle-size.mjs measures dist/index.js, dist/react/index.js, dist/governance/index.js, and dist/treasury/index.js.
- [ ] bundle-size-baseline.json stores baselines for all four entry points and the script exits non-zero when --strict thresholds are exceeded.
- [ ] npm run build && node scripts/report-bundle-size.mjs executes cleanly and prints per-subpath size deltas.

## Files

- `packages/sdk-ts/scripts/report-bundle-size.mjs`
- `packages/sdk-ts/bundle-size-baseline.json`
- `packages/sdk-ts/package.json`
