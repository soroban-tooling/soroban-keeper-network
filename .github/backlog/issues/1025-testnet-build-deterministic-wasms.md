---
title: "ops(testnet): build deterministic optimized WASMs for full post-audit contract suite"
labels: [contract, tooling, intermediate]
epic: E35
wave: 10
depends_on: [1019]
---

## Summary

Post-audit contracts must be compiled into reproducible, size-optimized Soroban WASMs before testnet dress rehearsals. Update scripts/optimize.sh if needed to include governance, governance-token, conditions, and task-bound verifier alongside registry and treasury, and record SHA-256 checksums.

## Acceptance criteria

- [ ] make wasm or scripts/optimize.sh builds optimized WASMs for keeper-registry, treasury, governance, governance-token, conditions, and task-bound verifier
- [ ] Each compiled WASM reports expected version() and fits well within Soroban ledger size limits
- [ ] Build checksums and toolchain versions are archived for testnet deployment verification

## Files

- `scripts/optimize.sh`
- `Makefile`
- `docs/DEPLOYING.md`
