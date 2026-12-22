---
title: "feat(examples): harden ttl-extension and auction-settlement examples for v7 mainnet"
labels: [ts-sdk, enhancement, testing, intermediate]
epic: E36
wave: 10
depends_on: [1051, 1055]
---

## Summary

examples/ttl-extension/src/ttl-extension.ts and examples/auction-settlement/src/auction.ts target state-archival protection and deadline-driven auction clearing on Soroban. Update both packages for v7 SDK signatures, mainnet Soroban TTL bounds, and robust RPC error handling.

## Acceptance criteria

- [ ] Both examples pass build, lint, and automated test suites against v7 SDK
- [ ] TTL extension and auction deadline parameters respect MIN_TTL_LEDGERS and MIN_LOCK_LEDGERS bounds
- [ ] Updated README instructions reflect mainnet deployment profiles and reward sizing

## Files

- `examples/ttl-extension/src/ttl-extension.ts`
- `examples/auction-settlement/src/auction.ts`
- `examples/ttl-extension/package.json`
- `examples/auction-settlement/package.json`
