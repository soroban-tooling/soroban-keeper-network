---
title: "test(fuzz): register new fuzz targets in CI runner and coverage scripts"
labels: [tooling, testing, docs, intermediate]
epic: E34
wave: 9
depends_on: [1005, 1006, 1007, 1008, 1009, 1010]
---

## Summary

scripts/run-fuzz-targets.sh and scripts/generate-fuzz-coverage.sh only enumerate the legacy keeper-registry fuzz binaries. Update both scripts, fuzz/src/seed.rs, and docs/FUZZING.md so every new treasury, governance, token, condition, and staking-dispute target runs in nightly fuzzing and generates coverage output.

## Acceptance criteria

- [ ] scripts/run-fuzz-targets.sh executes a bounded smoke run across all targets listed in fuzz/Cargo.toml with zero failures
- [ ] scripts/generate-fuzz-coverage.sh includes treasury, governance, governance-token, and condition crates
- [ ] docs/FUZZING.md documents corpus seeds and reproduction commands for all added targets

## Files

- `scripts/run-fuzz-targets.sh`
- `scripts/generate-fuzz-coverage.sh`
- `fuzz/src/seed.rs`
- `docs/FUZZING.md`
