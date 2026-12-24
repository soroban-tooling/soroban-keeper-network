---
title: "feat(ci): add release readiness orchestrator workflow checking CHANGELOG, tags, and lockstep versions"
labels: [tooling, enhancement, intermediate]
epic: E33
wave: 9
depends_on: [0982, 0984, 0985]
---

## Summary

With independent tag namespaces (v*, sdk-ts-v*, cli-v*, indexer-client-v*, rust-sdk-v*), releasing out of order or missing CHANGELOG.md entries causes tag failures mid-pipeline. Add a workflow_dispatch preflight workflow that validates CHANGELOG sections via scripts/extract-changelog-section.sh, checks workspace version alignment, verifies npm/crates.io prerequisite versions, and dry-runs release builds.

## Acceptance criteria

- [ ] .github/workflows/release-preflight.yml validates target version tags against CHANGELOG.md and package/crate manifests.
- [ ] Preflight verifies upstream SDK versions exist on npm/crates.io before allowing dependent CLI or Rust SDK releases.
- [ ] Outputs a structured release-readiness summary in GITHUB_STEP_SUMMARY.

## Files

- `.github/workflows/release-preflight.yml`
- `scripts/extract-changelog-section.sh`
- `CHANGELOG.md`
- `docs/DEPLOYING.md`
