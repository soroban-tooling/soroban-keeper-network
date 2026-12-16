---
title: "feat(ci): add hardened multi-arch Docker image and GHCR workflow for Rust indexer"
labels: [indexer, security, tooling, intermediate]
epic: E33
wave: 9
depends_on: [0988]
---

## Summary

Unlike keeper-bot-v2, the Rust indexer under indexer/ has no production Dockerfile or GHCR publishing workflow, forcing operators to compile Rust from source in deployment environments. Create a multi-stage cargo-chef/distroless non-root Dockerfile with SQLite/Postgres migration assets and a multi-arch linux/amd64,linux/arm64 build workflow with Trivy scanning.

## Acceptance criteria

- [ ] indexer/Dockerfile builds a minimal non-root image containing keeper-indexer and migrations/ with zero build toolchain leftovers.
- [ ] .github/workflows/indexer-image.yml builds on PRs, scans with Trivy, and pushes multi-arch tags on release tags.
- [ ] Container smoke test verifies healthcheck startup against a temporary SQLite or test database.

## Files

- `indexer/Dockerfile`
- `indexer/.dockerignore`
- `.github/workflows/indexer-image.yml`
