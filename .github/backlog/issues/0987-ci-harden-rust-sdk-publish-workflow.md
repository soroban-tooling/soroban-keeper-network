---
title: "feat(ci): harden rust-sdk-publish.yml with locked package verification and doc tests"
labels: [rust-sdk, tooling, enhancement, intermediate]
epic: E33
wave: 9
depends_on: []
---

## Summary

.github/workflows/rust-sdk-publish.yml publishes keeper-registry, treasury, and soroban-keeper-sdk to crates.io, yet does not verify cargo doc --no-deps or rust-sdk doc tests before publishing, nor check version consistency between support crates and rust-sdk/Cargo.toml. Add doc-test and docs-build gates plus strict semver alignment validation on pull requests and release tags.

## Acceptance criteria

- [ ] rust-sdk-publish.yml runs cargo test --doc --locked and cargo doc --no-deps --locked --package soroban-keeper-sdk with RUSTDOCFLAGS=-Dwarnings.
- [ ] Preflight check validates rust-sdk/Cargo.toml dependency pins match contracts/keeper-registry/Cargo.toml and contracts/treasury/Cargo.toml versions.
- [ ] Dry-run package verification runs cleanly on PRs touching rust-sdk or support crate manifests.

## Files

- `.github/workflows/rust-sdk-publish.yml`
- `rust-sdk/Cargo.toml`
- `contracts/keeper-registry/Cargo.toml`
- `contracts/treasury/Cargo.toml`
