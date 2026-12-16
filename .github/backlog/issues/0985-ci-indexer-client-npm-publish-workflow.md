---
title: "feat(ci): add packages/indexer-client npm publish workflow with OpenAPI drift gate"
labels: [indexer, ts-sdk, tooling, intermediate]
epic: E33
wave: 9
depends_on: []
---

## Summary

packages/sdk-ts and packages/cli both have dedicated npm publish workflows, whereas packages/indexer-client has no automated publish pipeline and could drift from indexer/openapi.yaml. Add .github/workflows/indexer-client-publish.yml triggered by indexer-client-v*.*.* tags, verifying generated OpenAPI types match indexer/openapi.yaml, running tests/lint/build, and publishing with npm provenance.

## Acceptance criteria

- [ ] .github/workflows/indexer-client-publish.yml validates tag-version match, runs generate:types with git diff check against indexer/openapi.yaml, and runs build/lint/test.
- [ ] Tarball smoke check verifies TypeScript consumers can import IndexerClient from packed output.
- [ ] Publishes @soroban-keeper-network/indexer-client with --access public --provenance.

## Files

- `.github/workflows/indexer-client-publish.yml`
- `packages/indexer-client/package.json`
- `indexer/openapi.yaml`
