---
title: "security(audit): freeze audit commit and publish reproducible WASM digest manifest"
labels: [security, contract, tooling, intermediate]
epic: E34
wave: 9
depends_on: [1011, 1013, 1014]
---

## Summary

External smart-contract auditors require an immutable commit hash, exact source line counts, and deterministic WASM SHA-256 digests across all in-scope contract crates. Freeze the pre-audit commit, run scripts/optimize.sh, and update docs/AUDIT_SCOPE.md and docs/AUDIT_PACKAGE.md with the verified handoff manifest.

## Acceptance criteria

- [ ] docs/AUDIT_SCOPE.md and docs/AUDIT_PACKAGE.md record the exact frozen commit SHA and updated source/test line counts
- [ ] scripts/optimize.sh produces deterministic release WASMs with SHA-256 hashes recorded for all in-scope contracts
- [ ] All contract tests, clippy checks, and fuzz smoke targets pass on the frozen commit

## Files

- `docs/AUDIT_SCOPE.md`
- `docs/AUDIT_PACKAGE.md`
- `scripts/optimize.sh`
- `Cargo.lock`
