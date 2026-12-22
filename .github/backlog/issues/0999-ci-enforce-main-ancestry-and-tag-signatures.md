---
title: "feat(ci): enforce main-branch ancestry and tag verification across all publish workflows"
labels: [security, tooling, intermediate]
epic: E33
wave: 9
depends_on: [0982, 0984, 0985, 0986, 0987]
---

## Summary

Publish workflows (release.yml, cli-publish.yml, sdk-ts-publish.yml, indexer-client-publish.yml, rust-sdk-publish.yml) trigger on any pushed matching tag without checking whether the tagged commit is actually reachable from main. Add a shared tag-ancestry check rejecting releases cut from unmerged feature branches and optionally enforcing signed tag verification.

## Acceptance criteria

- [ ] All release and publish workflows fetch main and verify git merge-base --is-ancestor <tag_commit> origin/main before building or publishing.
- [ ] Workflows log the exact verified commit SHA and tag signature status in GITHUB_STEP_SUMMARY.
- [ ] Attempting a workflow_dispatch or tag push on an unmerged commit fails prior to any artifact upload or registry publish.

## Files

- `.github/workflows/release.yml`
- `.github/workflows/cli-publish.yml`
- `.github/workflows/sdk-ts-publish.yml`
- `.github/workflows/rust-sdk-publish.yml`
