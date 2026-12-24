---
title: "fix(ci): fix malformed YAML step and expand release.yml to all protocol contract WASMs"
labels: [contract, bug, tooling, intermediate]
epic: E33
wave: 9
depends_on: []
---

## Summary

.github/workflows/release.yml currently contains a broken duplicate - name: Install Rust line without uses: in build-a, and only compiles and reproducibility-checks keeper_registry.wasm while ignoring treasury, governance, governance-token, oracle-client, and condition contracts. Fix the YAML syntax defect and parameterize build-a and build-b across every production contract WASM, verifying identical SHA256SUMS.txt across both clean runners.

## Acceptance criteria

- [ ] .github/workflows/release.yml parses cleanly with actionlint and removes the malformed duplicate Install Rust step.
- [ ] build-a and build-b compile, wasm-opt optimize, and cross-verify SHA-256 hashes for keeper-registry, treasury, governance, governance-token, oracle-client, and conditions/*.
- [ ] Release upload publishes every .optimized.wasm and consolidated SHA256SUMS.txt.

## Files

- `.github/workflows/release.yml`
- `scripts/optimize.sh`
- `docs/DEPLOYING.md`
