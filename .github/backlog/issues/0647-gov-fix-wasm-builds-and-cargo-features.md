---
title: "fix(governance): fix WASM builds by removing workspace testutils and adding cdylib"
labels: [contract, bug, tooling, intermediate]
epic: E24
wave: 6
depends_on: []
---

## Summary

Root Cargo.toml declares soroban-sdk with features = ["testutils"] in [workspace.dependencies], which contracts/governance/Cargo.toml inherits into non-dev dependencies and breaks wasm32-unknown-unknown release compilation. Meanwhile contracts/governance-token/Cargo.toml only lists crate-type = ["rlib"], omitting "cdylib" so no .wasm binary is produced.

## Acceptance criteria

- [ ] Root Cargo.toml [workspace.dependencies] removes features = ["testutils"] from soroban-sdk (keeping testutils only in [dev-dependencies] or behind the testutils feature).
- [ ] contracts/governance-token/Cargo.toml sets crate-type = ["cdylib", "rlib"].
- [ ] cargo build --locked --release --target wasm32-unknown-unknown compiles both keeper-governance and governance-token to .wasm without errors.

## Files

- `Cargo.toml`
- `contracts/governance/Cargo.toml`
- `contracts/governance-token/Cargo.toml`
