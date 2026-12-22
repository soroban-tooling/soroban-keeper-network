---
title: "ci(rust-sdk): enforce clippy, feature-flag matrix, and docs.rs builds in CI"
labels: [rust-sdk, tooling, testing, good-first-issue]
epic: E29
wave: 8
depends_on: [0853, 0877]
---

## Summary

Verify rust-sdk builds cleanly across feature combinations (--no-default-features, default, --all-features), passes strict clippy checks, and compiles docs.rs attributes without errors in .github/workflows/ci.yml.

## Acceptance criteria

- [ ] CI checks cargo check -p soroban-keeper-sdk --no-default-features and --all-features.
- [ ] CI runs cargo clippy -p soroban-keeper-sdk --all-targets -- -D warnings with zero warnings.
- [ ] CI runs RUSTDOCFLAGS='--cfg docsrs' cargo doc -p soroban-keeper-sdk --all-features --no-deps cleanly.

## Files

- `rust-sdk/Cargo.toml`
- `.github/workflows/ci.yml`
