---
title: "feat(examples): harden dca and limit-order examples for v7 mainnet conditions"
labels: [ts-sdk, oracle, enhancement, intermediate]
epic: E36
wave: 10
depends_on: [1051, 1055]
---

## Summary

examples/dca/src/dca.ts and examples/limit-order/src/limit-order.ts showcase recurring swaps and oracle-conditioned orders. Harden both examples against the v7 SDK, attach TimeWindowCondition and PriceThresholdCondition mainnet configurations, and verify error handling and tests.

## Acceptance criteria

- [ ] examples/dca and examples/limit-order pass TypeScript typecheck, lint, and unit test suites against v7 SDK
- [ ] Condition attachment and reward sizing follow finalized mainnet fee_bps and min_reward formulas
- [ ] Both README files document mainnet Reflector feed addresses and safe slippage bounds

## Files

- `examples/dca/src/dca.ts`
- `examples/limit-order/src/limit-order.ts`
- `examples/dca/package.json`
- `examples/limit-order/package.json`
