---
title: "fix(scripts): enforce --locked Cargo builds and reproducible WASM SHA-256 verification in deploy.sh"
labels: [contract, security, bug, intermediate]
epic: E33
wave: 9
depends_on: [0970]
---

## Summary

scripts/deploy.sh builds keeper-registry without --locked and invokes wasm-opt -Oz --strip-debug without the --enable-bulk-memory --enable-sign-ext --enable-mutable-globals flags used in .github/workflows/release.yml, causing local WASM hashes to diverge from reproducible release artifacts. Enforce cargo build --locked, align optimizer flags with scripts/optimize.sh and release.yml, and verify WASM SHA-256 against an expected checksum or release manifest.

## Acceptance criteria

- [ ] scripts/deploy.sh and scripts/optimize.sh pass --locked to cargo build and identical wasm-opt feature flags as .github/workflows/release.yml.
- [ ] scripts/deploy.sh computes and prints SHA-256 hashes of every optimized WASM and supports --expected-sha256 / checksums file verification before upload.
- [ ] Mismatched WASM checksums abort deployment prior to touching the Stellar network.

## Files

- `scripts/deploy.sh`
- `scripts/optimize.sh`
- `.github/workflows/release.yml`
- `docs/DEPLOYING.md`
