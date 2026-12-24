---
title: "feat(bot-v2): implement Reflector oracle feed reader and on-chain is_met fallback in src/conditions.ts"
labels: [keeper-bot, oracle, enhancement, intermediate]
epic: E27
wave: 7
depends_on: [0778]
---

## Summary

Replace the placeholder extractFeedIds() (returns []) and dummy currentPrice > 0n threshold check in examples/keeper-bot-v2/src/conditions.ts with real Reflector oracle simulation via Soroban RPC and condition-fallback integration.

## Acceptance criteria

- [ ] Extract oracle asset pair, direction, and 128-bit threshold accurately in src/conditions.ts
- [ ] Implement Reflector contract lastprice simulation reader for OracleFeedCache and fall back to registry.is_claimable RPC simulation via condition-fallback.ts when unknown condition formats appear
- [ ] Pass test/conditions.test.ts and test/condition-fallback.test.ts with real threshold comparison coverage

## Files

- `examples/keeper-bot-v2/src/conditions.ts`
- `examples/keeper-bot-v2/src/condition-fallback.ts`
- `examples/keeper-bot-v2/test/conditions.test.ts`
