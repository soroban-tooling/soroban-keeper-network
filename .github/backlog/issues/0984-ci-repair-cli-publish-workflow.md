---
title: "fix(ci): repair cli-publish.yml bin path check, add lint script, and run npm pack smoke test"
labels: [cli, bug, tooling, good-first-issue]
epic: E33
wave: 9
depends_on: [0907]
---

## Summary

.github/workflows/cli-publish.yml invokes npm run lint (which does not exist in packages/cli/package.json) and smoke-tests dist/bin.js (whereas package.json declares bin.skn as ./dist/index.js), causing any cli-v* release tag to fail. Add eslint config and lint script to packages/cli, update the workflow smoke test to pack and install the tarball, and verify --provenance publishing.

## Acceptance criteria

- [ ] packages/cli/package.json includes a working lint script verified in CI.
- [ ] cli-publish.yml tests the exact bin entry point declared in packages/cli/package.json via npm pack and global/npx execution in an isolated folder.
- [ ] Version check ensures tag cli-vX.Y.Z matches both package.json and packages/cli/src/version.ts.

## Files

- `.github/workflows/cli-publish.yml`
- `packages/cli/package.json`
- `packages/cli/src/index.ts`
