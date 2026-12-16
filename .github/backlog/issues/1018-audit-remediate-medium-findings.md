---
title: "fix(contract): remediate Medium audit findings and document accepted Low tradeoffs"
labels: [security, contract, correctness, intermediate]
epic: E34
wave: 9
depends_on: [1017]
---

## Summary

Medium severity findings and informational edge cases identified during the audit require either code fixes or explicit architectural sign-off so integrators understand protocol behavior. Apply Medium-tier code patches across registry, governance-token, and condition crates and record any accepted Low/Info tradeoffs in docs/AUDIT_SCOPE.md.

## Acceptance criteria

- [ ] Every Medium audit finding is resolved with a verified commit and corresponding test coverage
- [ ] Any accepted Low or Informational findings include explicit justification and operational mitigations in docs/AUDIT_SCOPE.md
- [ ] ABI and error enum compatibility is verified or version-bumped cleanly if any signature changed

## Files

- `contracts/keeper-registry/src/admin.rs`
- `contracts/governance-token/src/lib.rs`
- `contracts/conditions/price-threshold/src/lib.rs`
- `docs/AUDIT_SCOPE.md`
