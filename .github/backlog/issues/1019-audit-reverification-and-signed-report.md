---
title: "security(audit): complete auditor re-verification and publish signed final report"
labels: [security, docs, contract, intermediate]
epic: E34
wave: 9
depends_on: [1018]
---

## Summary

After remediations land, the external audit firm must re-verify every patched commit and issue a signed final report with residual-risk sign-off. Publish the final report artifact, verify its SHA-256 checksum, and link it from docs/AUDIT_SCOPE.md, SECURITY.md, and docs/MAINNET_READINESS.md.

## Acceptance criteria

- [ ] Auditor re-verification confirms all Critical, High, and Medium findings are fixed on the target commit
- [ ] Signed final audit report URL/path and SHA-256 digest are linked from docs/AUDIT_SCOPE.md and SECURITY.md
- [ ] Accepted residual risks carry explicit maintainer sign-off recorded in docs/AUDIT_SCOPE.md

## Files

- `docs/AUDIT_SCOPE.md`
- `SECURITY.md`
- `docs/MAINNET_READINESS.md`
