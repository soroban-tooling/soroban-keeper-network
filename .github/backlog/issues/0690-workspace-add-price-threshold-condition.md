---
title: "chore(workspace): add price-threshold-condition to root Cargo.toml members"
labels: [contract, tooling, good-first-issue]
epic: E25
wave: 6
depends_on: [0689]
---

## Summary

contracts/conditions/price-threshold is omitted from the workspace members list in root Cargo.toml, so cargo test --workspace and cargo fmt --all -- --check never built or tested it, allowing broken contract code to sit undetected.

## Acceptance criteria

- [ ] Root Cargo.toml members includes "contracts/conditions/price-threshold".
- [ ] contracts/conditions/price-threshold/Cargo.toml aligns soroban-sdk dependency version with workspace.
- [ ] cargo test --workspace --locked and cargo fmt --all -- --check run and pass all price-threshold-condition tests.

## Files

- `Cargo.toml`
- `contracts/conditions/price-threshold/Cargo.toml`
