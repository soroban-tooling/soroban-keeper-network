---
title: "fix(bot-v2): eliminate spend-ceiling TOCTOU race with atomic reserve and release"
labels: [keeper-bot, bug, correctness, advanced]
epic: E27
wave: 7
depends_on: [0771]
---

## Summary

Fix the concurrent check-then-act (TOCTOU) race on roundSpend in keeper-bot-v2's round loop where multiple concurrent async workers pass canSpend() simultaneously before any await finishes and calls chargeSpend(). Implement atomic reserveSpend(stroops) before submitting transactions and refundSpend(unused) on failure or early skip.

## Acceptance criteria

- [ ] Replace separate canSpend/chargeSpend calls with synchronous atomic reserveSpend(claim + exec) prior to async RPC submission
- [ ] Release unspent reservation if claim fails (lost race) or execution is skipped
- [ ] Add concurrency stress test proving total committed + in-flight spend never exceeds maxRoundSpendStroops under maxConcurrency > 1

## Files

- `examples/keeper-bot-v2/src/loop.ts`
- `examples/keeper-bot-v2/test/spend_ceiling.test.js`
