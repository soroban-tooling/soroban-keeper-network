---
title: "feat(indexer-client): regenerate OpenAPI types and expose openTasksByFeed endpoint"
labels: [indexer, ts-sdk, enhancement, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

indexer/openapi.yaml and indexer/src/api/rest.rs expose GET /v1/feeds/open-tasks and updated schemas, but packages/indexer-client/src/generated/openapi-types.ts and IndexerClient in src/client.ts are out of date. Regenerate OpenAPI TypeScript definitions and add openTasksByFeed (and any other new OpenAPI endpoints) to IndexerClient.

## Acceptance criteria

- [ ] openapi-types.ts is regenerated directly from indexer/openapi.yaml via npm run generate:types with zero manual edits.
- [ ] IndexerClient exposes openTasksByFeed(params) calling GET /feeds/open-tasks with typed query params and response.
- [ ] Unit tests in packages/indexer-client/src/client.test.ts verify request URL, query encoding, and response typing.

## Files

- `packages/indexer-client/src/generated/openapi-types.ts`
- `packages/indexer-client/src/types.ts`
- `packages/indexer-client/src/client.ts`
- `packages/indexer-client/src/client.test.ts`
