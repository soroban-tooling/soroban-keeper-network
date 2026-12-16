---
title: "feat(ci): sign all published GHCR container images with cosign and attach SBOMs"
labels: [security, tooling, enhancement, advanced]
epic: E33
wave: 9
depends_on: [0988, 0989, 0990, 0991]
---

## Summary

Even with multi-arch Docker builds, operators pulling keeper-bot-v2, indexer, dashboard, or ops images from GHCR cannot cryptographically verify image provenance. Add keyless Sigstore cosign image digest signing plus SPDX/CycloneDX SBOM and SLSA provenance attestations across all four container publishing workflows. Document cosign verify commands for deployment operators.

## Acceptance criteria

- [ ] Each image workflow signs pushed image digests (not mutable tags) using cosign with OIDC identity.
- [ ] Buildx provenance and SBOM flags attach verifiable attestations to every published GHCR manifest.
- [ ] docs/DEPLOYING.md documents cosign verify commands for all four container images.

## Files

- `.github/workflows/bot-v2-image.yml`
- `.github/workflows/indexer-image.yml`
- `.github/workflows/dashboard-image.yml`
- `.github/workflows/ops-image.yml`
- `docs/DEPLOYING.md`
