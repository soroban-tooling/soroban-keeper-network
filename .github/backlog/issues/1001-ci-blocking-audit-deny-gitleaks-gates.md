---
title: "ci(security): enforce cargo-audit, cargo-deny, and gitleaks as blocking release branch gates"
labels: [security, tooling, intermediate]
epic: E34
wave: 9
depends_on: []
---

## Summary

While .github/workflows/ci.yml runs cargo-audit and cargo-deny and pr-hygiene.yml runs gitleaks on PRs, release tag workflows (.github/workflows/release.yml and rust-sdk-publish.yml) do not block on advisory vulnerability, license, or secret-scan checks. Make cargo-audit, cargo-deny, and gitleaks mandatory blocking gates across main, release branches, and release.yml without continue-on-error waivers.

## Acceptance criteria

- [ ] ci.yml and release.yml execute cargo audit --locked, cargo deny check, and gitleaks with zero continue-on-error bypasses.
- [ ] deny.toml license and ban policies cover all workspace crates including governance, treasury, indexer, and conditions.
- [ ] Any unallowed advisory or leaked credential blocks release artifact generation.

## Files

- `.github/workflows/ci.yml`
- `.github/workflows/pr-hygiene.yml`
- `.github/workflows/release.yml`
- `deny.toml`
