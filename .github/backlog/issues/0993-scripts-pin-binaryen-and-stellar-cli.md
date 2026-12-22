---
title: "feat(scripts): pin binaryen and Stellar CLI versions via .tool-versions across scripts and CI"
labels: [tooling, contract, correctness, good-first-issue]
epic: E33
wave: 9
depends_on: [0972]
---

## Summary

While .github/workflows/release.yml parses binaryen from .tool-versions, scripts/optimize.sh and scripts/deploy.sh accept whatever local stellar CLI or wasm-opt version happens to be on PATH, risking subtle WASM bytecode differences. Pin stellar-cli alongside binaryen and rust in .tool-versions / rust-toolchain.toml, and emit clear warnings or strict-mode errors when local tool versions differ.

## Acceptance criteria

- [ ] .tool-versions records pinned versions for binaryen and stellar-cli used in release builds.
- [ ] scripts/optimize.sh and scripts/deploy.sh check local wasm-opt and stellar CLI versions against .tool-versions and fail in --strict mode on mismatch.
- [ ] docs/DEPLOYING.md explains reproducing identical CI WASM hashes locally using .tool-versions.

## Files

- `.tool-versions`
- `scripts/optimize.sh`
- `scripts/deploy.sh`
- `docs/DEPLOYING.md`
