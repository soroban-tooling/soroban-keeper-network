---
title: "chore(ci): build and upload WASM artifacts for all condition contracts"
labels: [contract, tooling, observability, good-first-issue]
epic: E25
wave: 6
depends_on: [0690, 0698]
---

## Summary

.github/workflows/ci.yml's build-wasm job and Makefile's wasm target currently only build time-window-condition, leaving price-threshold-condition, oracle-deviation-condition, and composite-condition unchecked for WASM release compilation and binary size.

## Acceptance criteria

- [ ] .github/workflows/ci.yml build-wasm builds release WASMs for price-threshold-condition, oracle-deviation-condition, and composite-condition and uploads each artifact.
- [ ] Makefile wasm target compiles all four condition contracts.
- [ ] CI wasm-size advisory job reports optimized binary sizes for all condition contracts.

## Files

- `.github/workflows/ci.yml`
- `Makefile`
