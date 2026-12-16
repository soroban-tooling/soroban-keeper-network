---
title: "feat(ci): add multi-arch Docker image and GHCR workflow for ops canary and contract-monitor"
labels: [observability, tooling, enhancement, intermediate]
epic: E33
wave: 9
depends_on: [0945, 0962]
---

## Summary

ops/canary and ops/contract-monitor have no container image or publishing workflow, preventing operators from running the full monitoring stack directly from versioned GHCR images via ops/docker-compose.yml. Add ops/Dockerfile supporting both canary and contract-monitor entrypoints as a non-root Node image and publish multi-arch tags on release tags.

## Acceptance criteria

- [ ] ops/Dockerfile builds a hardened non-root image containing @soroban-keeper-network/sdk and ops/ entrypoints.
- [ ] .github/workflows/ops-image.yml builds linux/amd64,linux/arm64 manifests, runs Trivy scan, and pushes to GHCR on release tags.
- [ ] ops/docker-compose.yml optional monitor/canary services reference the versioned image.

## Files

- `ops/Dockerfile`
- `.github/workflows/ops-image.yml`
- `ops/docker-compose.yml`
