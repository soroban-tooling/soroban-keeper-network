---
title: "docs(audit): complete threat model coverage for verifier callbacks, governance takeover, and oracle manipulation"
labels: [security, docs, contract, advanced]
epic: E34
wave: 9
depends_on: [1000]
---

## Summary

docs/AUDIT_SCOPE.md explicitly flags that the dedicated verifier threat model write-up was never completed, and docs/THREAT_MODEL.md summarizes verifier callbacks, governance takeover, and oracle feed manipulation only at a high level. Expand docs/THREAT_MODEL.md with concrete attack vectors, trust boundaries, Soroban cross-contract call failure semantics, governance snapshot/quorum defenses, and stale-oracle protections.

## Acceptance criteria

- [ ] docs/THREAT_MODEL.md includes detailed threat analysis for malicious/reentrant/budget-exhausting verifier callbacks referencing contracts/keeper-registry/src/verifier.rs.
- [ ] Governance takeover scenarios (flash voting, quorum manipulation, timelock bypass, irreversible admin migration) and oracle manipulation (stale timestamps, decimal mismatch, deviation bypass) have explicit mitigations and residual risk ratings.
- [ ] AUDIT_SCOPE.md and VERIFIER_DESIGN.md link to the completed threat model sections.

## Files

- `docs/THREAT_MODEL.md`
- `docs/VERIFIER_DESIGN.md`
- `docs/GOVERNANCE_SECURITY_REVIEW.md`
- `docs/ORACLE_DESIGN.md`
- `docs/AUDIT_SCOPE.md`
