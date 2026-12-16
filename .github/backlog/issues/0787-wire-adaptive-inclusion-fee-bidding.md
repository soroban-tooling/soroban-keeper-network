---
title: "feat(bot-v2): wire adaptive Soroban inclusion fee bidding from fees.ts into transaction builder"
labels: [keeper-bot, enhancement, performance, intermediate]
epic: E27
wave: 7
depends_on: [0786]
---

## Summary

Integrate getAdaptiveFee from examples/keeper-bot-v2/src/fees.ts into the Soroban transaction submission pool so claim_task and execute_task bid competitive p90 inclusion fees clamped by the operator's feeCeilingStroops.

## Acceptance criteria

- [ ] Query getAdaptiveFee once per round (or TTL window) and apply recommendedFee plus simulated resource fee to Soroban transactions
- [ ] Respect configured feePercentile, feeMultiplier, and feeCeilingStroops while falling back to BASE_FEE when RPC fee stats fail
- [ ] Verify adaptive fee metrics and ceiling-applied counters update accurately

## Files

- `examples/keeper-bot-v2/src/fees.ts`
- `examples/keeper-bot-v2/src/tx_pool.ts`
- `examples/keeper-bot-v2/src/config.ts`
