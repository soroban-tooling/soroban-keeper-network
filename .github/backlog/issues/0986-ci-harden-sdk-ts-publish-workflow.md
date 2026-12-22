---
title: "feat(ci): harden sdk-ts-publish.yml with npm ci, tarball pack check, and SBOM generation"
labels: [ts-sdk, tooling, enhancement, good-first-issue]
epic: E33
wave: 9
depends_on: []
---

## Summary

.github/workflows/sdk-ts-publish.yml uses npm install instead of deterministic npm ci and tests examples/node-signing against the local workspace rather than the actual packed npm tarball. Switch to npm ci, add an npm pack consumer verification step, and attach a CycloneDX SBOM artifact for each published SDK version.

## Acceptance criteria

- [ ] sdk-ts-publish.yml runs npm ci using committed lockfiles and fails if package-lock.json is out of sync.
- [ ] Smoke test installs the packed .tgz tarball into examples/node-signing before running tsc --noEmit.
- [ ] Workflow generates and uploads a CycloneDX SBOM artifact for the published SDK release.

## Files

- `.github/workflows/sdk-ts-publish.yml`
- `packages/sdk-ts/package.json`
- `packages/sdk-ts/package-lock.json`
