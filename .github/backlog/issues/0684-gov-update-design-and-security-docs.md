---
title: "chore(docs): update GOVERNANCE_DESIGN.md and GOVERNANCE_SECURITY_REVIEW.md"
labels: [docs, security, good-first-issue]
epic: E24
wave: 6
depends_on: [0645, 0653, 0660, 0669]
---

## Summary

Document all E24 governance and $KPRS fixes across docs/GOVERNANCE_DESIGN.md, docs/GOVERNANCE_SECURITY_REVIEW.md, and docs/GOVERNANCE_AUDIT_SCOPE.md so auditors and operators have an accurate specification of snapshot-at-created_at-1, live total_supply quorum, real execute_proposal cross-contract dispatch, and token self-transfer/TTL protections.

## Acceptance criteria

- [ ] docs/GOVERNANCE_DESIGN.md documents all GovernableAction variants, timelock CEI guarantees, cancel_proposal, and two-step admin handoff.
- [ ] docs/GOVERNANCE_SECURITY_REVIEW.md records resolved status and verification details for self-transfer, same-ledger voting, no-op execute_proposal, initialize auth, and TTL findings.
- [ ] scripts/check-md-links.py passes with zero broken markdown links.

## Files

- `docs/GOVERNANCE_DESIGN.md`
- `docs/GOVERNANCE_SECURITY_REVIEW.md`
- `docs/GOVERNANCE_AUDIT_SCOPE.md`
