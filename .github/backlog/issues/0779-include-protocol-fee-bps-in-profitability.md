---
title: "fix(bot-v2): include protocol fee_bps deduction and verifier fee in profitability.ts"
labels: [keeper-bot, bug, correctness, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

Fix estimateTaskProfitability in examples/keeper-bot-v2/src/profitability.ts which computes netProfit as reward - totalEstimatedFees without deducting the registry's protocol fee_bps (up to 10%) or using simulated verifier fees. On high-fee or tight-margin tasks, the bot currently overestimates net reward and can claim unprofitable tasks.

## Acceptance criteria

- [ ] Add feeBps (fetched from registry get_fee_bps/admin config) and optional simulatedVerifierFeeStroops to ProfitabilityConfig / EvaluatedCandidate
- [ ] Compute netReward = reward - (reward * BigInt(feeBps)) / 10_000n before subtracting claim, execute, and verifier gas costs
- [ ] Update test/profitability.test.ts to cover non-zero fee_bps and custom verifier surcharge edge cases

## Files

- `examples/keeper-bot-v2/src/profitability.ts`
- `examples/keeper-bot-v2/src/types.ts`
- `examples/keeper-bot-v2/test/profitability.test.ts`
