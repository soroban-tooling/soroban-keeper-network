---
title: "security(bounty): finalize and publish bug bounty scope, payout tiers, and triage SLA"
labels: [security, docs, contract, intermediate]
epic: E34
wave: 9
depends_on: [1019, 1020, 1021, 1022, 1023]
---

## Summary

docs/BUG_BOUNTY.md currently focuses on KeeperRegistry and Treasury while SECURITY.md still describes an interim pre-audit bounty cap. Finalize the public bug bounty program covering all audited v7+ contracts, payout tiers, safe-harbor terms, and Immunefi/GitHub advisory triage workflows.

## Acceptance criteria

- [ ] docs/BUG_BOUNTY.md lists exact in-scope contracts including governance, governance-token, and condition contracts alongside excluded illustrative examples
- [ ] Payout tiers, severity definitions, duplicate-handling rules, and safe-harbor commitments are aligned between docs/BUG_BOUNTY.md and SECURITY.md
- [ ] Triage SLA, encrypted PGP/advisory submission channel, and KYC/payout funding workflow are documented and linked

## Files

- `docs/BUG_BOUNTY.md`
- `SECURITY.md`
- `docs/AUDIT_SCOPE.md`
