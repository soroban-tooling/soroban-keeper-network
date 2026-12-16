---
title: "chore(docs): integrate GovernanceError and TokenError into check-error-docs.sh and ERRORS.md"
labels: [contract, docs, tooling, good-first-issue]
epic: E24
wave: 6
depends_on: [0668, 0646, 0651]
---

## Summary

contracts/governance-token defines TokenError inline in lib.rs (invisible to scripts/check-error-docs.sh which scans contracts/*/src/errors.rs) and contracts/governance/src/errors.rs was orphaned from lib.rs. Wire both into errors.rs modules and document every variant in docs/ERRORS.md.

## Acceptance criteria

- [ ] contracts/governance-token/src/errors.rs holds TokenError and is included via mod errors in lib.rs.
- [ ] contracts/governance/src/errors.rs holds the active GovernanceError enum with all variants.
- [ ] docs/ERRORS.md documents every TokenError and GovernanceError discriminant and scripts/check-error-docs.sh passes.

## Files

- `contracts/governance-token/src/errors.rs`
- `contracts/governance-token/src/lib.rs`
- `contracts/governance/src/errors.rs`
- `docs/ERRORS.md`
