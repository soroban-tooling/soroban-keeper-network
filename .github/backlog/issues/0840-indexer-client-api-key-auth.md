---
title: "feat(indexer-client): add apiKey header authentication to REST and WebSocket clients"
labels: [indexer, ts-sdk, security, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

indexer/src/api/auth.rs enforces API key authentication via x-api-key or Authorization: Bearer headers, but IndexerClientOptions in packages/indexer-client/src/client.ts and SubscribeOptions in websocket.ts have no apiKey option. Add apiKey support to both clients without exposing credentials in thrown errors.

## Acceptance criteria

- [ ] IndexerClientOptions accepts optional apiKey string and attaches x-api-key header to all GET requests.
- [ ] subscribeToEvents supports apiKey authentication (via query/subprotocol/headers supported by WebSocketImpl) without leaking the key in error messages or logs.
- [ ] Tests in client.test.ts and websocket.test.ts verify x-api-key transmission and redaction.

## Files

- `packages/indexer-client/src/client.ts`
- `packages/indexer-client/src/websocket.ts`
- `packages/indexer-client/src/types.ts`
- `packages/indexer-client/src/client.test.ts`
- `packages/indexer-client/src/websocket.test.ts`
