---
title: "perf(keeper-registry): trim WASM binary size and tighten wasm-size CI check"
labels: [contract, performance, tooling, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

Soroban enforces strict per-contract WASM size and ledger-footprint limits on mainnet. Audit keeper_registry.wasm and keeper_treasury.wasm using scripts/optimize.sh, strip redundant log! formatting strings in release builds, share duplicate validation/error paths, and record size budgets in .github/workflows/ci.yml.

## Acceptance criteria

- [ ] scripts/optimize.sh builds and optimizes both keeper-registry and keeper-treasury WASMs cleanly.
- [ ] Redundant format-string bloat in contracts/keeper-registry/src/task.rs and admin.rs is guarded or removed, measurably reducing optimized .wasm size.
- [ ] CI wasm-size job reports optimized sizes for both keeper-registry and keeper-treasury against target thresholds.

## Files

- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/admin.rs`
- `scripts/optimize.sh`
- `.github/workflows/ci.yml`
