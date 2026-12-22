---
title: "chore(ci): build and upload governance and governance-token WASMs in CI"
labels: [contract, tooling, observability, good-first-issue]
epic: E24
wave: 6
depends_on: [0647]
---

## Summary

.github/workflows/ci.yml's required build-wasm job only compiles keeper-registry, keeper-treasury, and time-window-condition, leaving keeper-governance and governance-token unbuilt in CI. Add both contracts to build-wasm, wasm-size, and Makefile's wasm target.

## Acceptance criteria

- [ ] .github/workflows/ci.yml build-wasm builds keeper-governance and governance-token for wasm32-unknown-unknown and uploads both WASM artifacts.
- [ ] Makefile wasm target compiles both governance contracts unconditionally without conditional shell guards.
- [ ] CI wasm-size job reports optimized sizes for keeper_governance.wasm and governance_token.wasm.

## Files

- `.github/workflows/ci.yml`
- `Makefile`
