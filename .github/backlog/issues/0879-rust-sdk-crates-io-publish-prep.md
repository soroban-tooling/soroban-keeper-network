---
title: "chore(rust-sdk): prepare soroban-keeper-sdk for crates.io publish"
labels: [rust-sdk, tooling, good-first-issue]
epic: E29
wave: 8
depends_on: [0875, 0877, 0878]
---

## Summary

Prepare rust-sdk/Cargo.toml and dependent contract manifests for crates.io publishing by verifying package metadata, version alignment across keeper-registry/treasury/governance dependencies, excluded dev artifacts, and clean cargo publish --dry-run execution.

## Acceptance criteria

- [ ] rust-sdk/Cargo.toml includes complete crates.io metadata (documentation, license, repository, readme, exclude rules) and versioned path dependencies.
- [ ] Any workspace-relative or dev-dependency issues blocking cargo package are resolved.
- [ ] cargo publish --dry-run -p soroban-keeper-sdk --allow-dirty (or clean git tree) succeeds without errors.

## Files

- `rust-sdk/Cargo.toml`
- `rust-sdk/README.md`
- `rust-sdk/VERSIONING.md`
