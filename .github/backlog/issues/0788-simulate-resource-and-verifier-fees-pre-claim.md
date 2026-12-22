---
title: "feat(bot-v2): implement Soroban simulation resource-fee estimation for profitability and verifier surcharge"
labels: [keeper-bot, performance, correctness, advanced]
epic: E27
wave: 7
depends_on: [0779, 0787]
---

## Summary

Replace hardcoded constant gas guesses in profitability.ts with live Soroban RPC simulateTransaction resource-fee estimates (and verifier-attached execution overhead estimates) as required by docs/VERIFIER_DESIGN.md section 3.3.

## Acceptance criteria

- [ ] Simulate claim_task and execute_task (when verifier is attached or simulation is enabled) to obtain minResourceFee before profitability filtering
- [ ] Feed simulated resource costs into estimateTaskProfitability and spend reservation
- [ ] Fall back safely to conservative default fee estimates with warning metrics if dry-run simulation is unavailable

## Files

- `examples/keeper-bot-v2/src/fees.ts`
- `examples/keeper-bot-v2/src/profitability.ts`
- `examples/keeper-bot-v2/src/tx_pool.ts`
