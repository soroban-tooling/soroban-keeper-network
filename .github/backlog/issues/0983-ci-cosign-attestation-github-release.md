---
title: "feat(ci): sign GitHub release checksums, WASMs, and SBOMs with Sigstore cosign attestations"
labels: [security, tooling, enhancement, advanced]
epic: E33
wave: 9
depends_on: [0982]
---

## Summary

.github/workflows/release.yml generates SHA256SUMS.txt and CycloneDX SBOMs without cryptographic signatures or SLSA build provenance attestations. Add id-token: write permissions and integrate sigstore/cosign-installer plus GitHub artifact attestations to sign SHA256SUMS.txt, WASM binaries, and SBOMs. Document offline verification commands in docs/DEPLOYING.md.

## Acceptance criteria

- [ ] release.yml signs SHA256SUMS.txt and release bundles using keyless OIDC cosign and attaches .sigstore.json bundles to the GitHub Release.
- [ ] actions/attest-build-provenance generates verifiable SLSA provenance for all release WASM binaries.
- [ ] docs/DEPLOYING.md includes exact cosign verify-blob and gh attestation verify commands for operators.

## Files

- `.github/workflows/release.yml`
- `docs/DEPLOYING.md`
- `SECURITY.md`
