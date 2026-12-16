---
title: "docs(release): publish v1.0.0 release tag, checksums, and artifact manifest"
labels: [tooling, contract, docs, intermediate]
epic: E37
wave: 10
depends_on: [1079, 1099, 1101]
---

## Summary

Create the signed v1.0.0 Git release and publish verifiable checksums for all optimized contract WASMs alongside published @soroban-keeper-network/sdk, @soroban-keeper-network/cli, and soroban-keeper-sdk crate versions.

## Acceptance criteria

- [ ] Git tag v1.0.0 points to the exact verified mainnet release commit
- [ ] GitHub Release includes release notes from scripts/extract-changelog-section.sh and SHA256SUMS matching mainnet WASMs
- [ ] Published npm and crates.io versions match package.json and Cargo.toml manifests

## Files

- `CHANGELOG.md`
- `docs/DEPLOYMENTS.md`
- `scripts/optimize.sh`
