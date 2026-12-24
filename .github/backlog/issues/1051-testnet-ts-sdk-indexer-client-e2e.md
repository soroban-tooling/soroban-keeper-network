---
title: "test(e2e): verify TS SDK and indexer-client against live testnet v7 contracts"
labels: [ts-sdk, indexer, testing, intermediate]
epic: E35
wave: 10
depends_on: [1027]
---

## Summary

packages/sdk-ts and packages/indexer-client form the primary browser and Node integration layer for dApp teams. Run an end-to-end integration test suite against the live Stellar Testnet v7 contracts exercising task lifecycle, batch registration, governance queries, treasury views, and WebSocket event streaming.

## Acceptance criteria

- [ ] checkContractCompatibility in packages/sdk-ts/src/version.ts accepts live testnet VERSION 7 without warnings
- [ ] REST queries and /v1/stream WebSocket subscriptions in packages/indexer-client receive live task and staking events
- [ ] Full register -> claim -> execute -> withdraw and governance read flows pass against testnet RPC

## Files

- `packages/sdk-ts/src/client.ts`
- `packages/sdk-ts/src/version.ts`
- `packages/indexer-client/src/`
- `packages/sdk-ts/test/`
