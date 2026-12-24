---
title: "docs(audit): formalize cross-contract invariants I-1..I-11, T-1..T-3, and G-1..G-3 with executable tests"
labels: [contract, testing, docs, advanced]
epic: E34
wave: 9
depends_on: [1000]
---

## Summary

docs/INVARIANTS.md currently documents only registry invariants I-1 through I-7 and leaves I-8..I-11 (TTL/staking), T-1..T-3 (treasury), and governance invariants (G-1..G-3) scattered across separate design documents. Consolidate every invariant identifier into docs/INVARIANTS.md and ensure each has a dedicated executable assertion function and proptest/integration test across registry, treasury, and governance crates.

## Acceptance criteria

- [ ] docs/INVARIANTS.md specifies formal plain-language statements and mathematical predicates for I-1..I-11, T-1..T-3, and G-1..G-3.
- [ ] Every invariant maps 1-to-1 to an executable property or integration test in contracts/keeper-registry, contracts/treasury, and contracts/governance.
- [ ] Cross-contract fee sweep and governance-admin execution invariants pass under cargo test --locked.

## Files

- `docs/INVARIANTS.md`
- `contracts/keeper-registry/src/invariants.rs`
- `contracts/keeper-registry/src/test/property.rs`
- `contracts/treasury/src/test/conservation.rs`
- `contracts/governance/src/lib.rs`
