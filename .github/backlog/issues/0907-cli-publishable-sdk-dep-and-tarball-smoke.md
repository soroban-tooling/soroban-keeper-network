---
title: "fix(cli): replace local file SDK dependency with publishable semver range and tarball smoke test"
labels: [cli, bug, tooling, intermediate]
epic: E30
wave: 8
depends_on: []
---

## Summary

packages/cli/package.json pins @soroban-keeper-network/sdk to file:../sdk-ts, and .github/workflows/cli-publish.yml both relies on mutating package.json at publish time and smoke-tests a nonexistent dist/bin.js path instead of dist/index.js. Configure a publishable workspace/semver dependency strategy and add a missing lint script in packages/cli/package.json. Add an npm pack tarball install smoke test that executes skn --version and skn --help in an isolated temp directory.

## Acceptance criteria

- [ ] packages/cli/package.json defines a valid lint script and uses a publishable SDK dependency specification compatible with npm pack and workspace builds.
- [ ] .github/workflows/cli-publish.yml verifies dist/index.js matching package.json bin.skn instead of dist/bin.js.
- [ ] Running npm pack on packages/cli and installing the resulting tarball into a clean temporary project successfully executes npx skn --version.

## Files

- `packages/cli/package.json`
- `packages/cli/src/index.ts`
- `.github/workflows/cli-publish.yml`
