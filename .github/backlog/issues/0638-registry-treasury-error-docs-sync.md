---
title: "chore(docs): synchronize KeeperError and TreasuryError variants with docs/ERRORS.md"
labels: [contract, docs, tooling, good-first-issue]
epic: E23
wave: 6
depends_on: [0607, 0609, 0623]
---

## Summary

CI runs scripts/check-error-docs.sh as a required check to ensure every variant in contracts/*/src/errors.rs is documented in docs/ERRORS.md with its exact numeric discriminant. Audit all E23 additions in KeeperError and TreasuryError and update docs/ERRORS.md and sdk-ts/rust-sdk error maps.

## Acceptance criteria

- [ ] bash scripts/check-error-docs.sh exits 0 with zero missing or mismatched discriminants.
- [ ] packages/sdk-ts/src/errors.ts, packages/sdk-ts/src/treasury/errors.ts, and rust-sdk/src/error.rs decode all new KeeperError and TreasuryError codes.
- [ ] docs/ERRORS.md includes clear remediation guidance for each new variant.

## Files

- `docs/ERRORS.md`
- `contracts/keeper-registry/src/errors.rs`
- `contracts/treasury/src/errors.rs`
- `packages/sdk-ts/src/errors.ts`
- `rust-sdk/src/error.rs`
