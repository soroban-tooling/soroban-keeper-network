---
title: "chore(tooling): register reference verifiers in Cargo workspace and CI build-wasm job"
labels: [contract, tooling, intermediate]
epic: E25
wave: 6
depends_on: [0705, 0709, 0711, 0712]
---

## Summary

Add all reference verifier crates to the root Cargo.toml workspace members list and extend the build-wasm job in .github/workflows/ci.yml and Makefile. Right now only keeper-registry and task-bound/test-support are tracked, leaving new verifier WASM artifacts unverified in CI.

## Acceptance criteria

- [ ] Add signature, oracle, target-state, and multisig verifier crates to root Cargo.toml members
- [ ] Update .github/workflows/ci.yml build-wasm job and Makefile to compile all reference verifiers for wasm32-unknown-unknown
- [ ] Confirm cargo test --workspace --locked passes with all verifier crates included

## Files

- `Cargo.toml`
- `.github/workflows/ci.yml`
- `Makefile`
