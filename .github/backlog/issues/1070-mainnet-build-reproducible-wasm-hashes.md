---
title: "ops(mainnet): build mainnet release WASMs and verify reproducible SHA-256 match"
labels: [contract, security, tooling, intermediate]
epic: E36
wave: 10
depends_on: [1019, 1025]
---

## Summary

docs/MAINNET_READINESS.md requires proof that the release WASM hash matches both the audited commit and independent reproducible-build output. Build the full mainnet contract suite from the audited release commit in CI and locally via scripts/optimize.sh, confirming byte-identical SHA-256 digests.

## Acceptance criteria

- [ ] Local reproducible build output matches CI release-artifact SHA-256 digests bit-for-bit for every contract WASM
- [ ] Digests match the audited post-remediation commit recorded in docs/AUDIT_SCOPE.md
- [ ] Release WASM artifacts and checksum file are attached to the release record

## Files

- `scripts/optimize.sh`
- `docs/DEPLOYING.md`
- `docs/AUDIT_SCOPE.md`
- `docs/MAINNET_READINESS.md`
