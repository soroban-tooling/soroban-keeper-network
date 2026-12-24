---
title: "fix(treasury): add NoUnallocatedBalance error and distribution event"
labels: [contract, enhancement, observability, intermediate]
epic: E23
wave: 6
depends_on: [0605]
---

## Summary

Treasury::distribute_balance needs a typed error when no unallocated tokens are available to distribute and a structured event so indexers can distinguish push-swept balance distributions from pull-funded distribute calls. Add TreasuryError::NoUnallocatedBalance in contracts/treasury/src/errors.rs and emit_balance_distributed in contracts/treasury/src/events.rs.

## Acceptance criteria

- [ ] TreasuryError::NoUnallocatedBalance is assigned the next free discriminant in contracts/treasury/src/errors.rs without renumbering existing variants.
- [ ] contracts/treasury/src/events.rs emits a balance-distribution event containing the caller, unallocated amount, credited_total, and recipient breakdown.
- [ ] docs/ERRORS.md documents NoUnallocatedBalance so scripts/check-error-docs.sh exits 0.

## Files

- `contracts/treasury/src/errors.rs`
- `contracts/treasury/src/events.rs`
- `contracts/treasury/src/distribution.rs`
- `docs/ERRORS.md`
