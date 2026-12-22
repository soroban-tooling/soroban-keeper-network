---
title: "feat(indexer-client): add AbortSignal and request timeout support to IndexerClient"
labels: [indexer, ts-sdk, enhancement, good-first-issue]
epic: E28
wave: 8
depends_on: []
---

## Summary

IndexerClient.get in packages/indexer-client/src/client.ts passes no AbortSignal or timeout to fetchFn, allowing stalled indexer connections to hang keeper loops or React components indefinitely. Add default timeoutMs in IndexerClientOptions and per-method AbortSignal parameters.

## Acceptance criteria

- [ ] IndexerClientOptions accepts optional timeoutMs and every IndexerClient method accepts optional { signal?: AbortSignal }.
- [ ] Caller signal and timeout signal are combined via AbortSignal.any (with clean fallback if needed) and forwarded to fetchFn.
- [ ] Tests in client.test.ts verify aborted requests reject cleanly and timers are cleared on normal completion.

## Files

- `packages/indexer-client/src/client.ts`
- `packages/indexer-client/src/client.test.ts`
