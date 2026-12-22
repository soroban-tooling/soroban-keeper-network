---
title: "feat(ci): upgrade bot-v2-image.yml to multi-arch linux/amd64 and linux/arm64 with Trivy scan"
labels: [keeper-bot, security, tooling, intermediate]
epic: E33
wave: 9
depends_on: []
---

## Summary

.github/workflows/bot-v2-image.yml builds only the runner host architecture (amd64) without vulnerability scanning, provenance/SBOM attestations, or non-root runtime verification. Enable QEMU and Docker Buildx platforms linux/amd64,linux/arm64, add Trivy CRITICAL/HIGH vulnerability gating, and assert the built container executes as a non-root UID.

## Acceptance criteria

- [ ] bot-v2-image.yml builds multi-arch linux/amd64 and linux/arm64 manifests on release tags.
- [ ] Trivy container scan blocks publishing if unfixed CRITICAL/HIGH OS or dependency vulnerabilities are detected.
- [ ] PR validation verifies the container image runs as a non-root user and passes health probe startup checks.

## Files

- `.github/workflows/bot-v2-image.yml`
- `examples/keeper-bot-v2/Dockerfile`
