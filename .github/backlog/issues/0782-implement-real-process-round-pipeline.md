---
title: "feat(bot-v2): implement full processRound() execution pipeline in src/loop.ts"
labels: [keeper-bot, enhancement, advanced]
epic: E27
wave: 7
depends_on: [0777, 0779, 0781]
---

## Summary

Replace the stubbed placeholder processRound() in examples/keeper-bot-v2/src/loop.ts (which currently returns processed: 0 unconditionally) with the real concurrent round pipeline: filter expired/non-claimable tasks, pre-check oracle conditions, evaluate profitability, rank descending, and dispatch bounded worker pool claims and executions.

## Acceptance criteria

- [ ] Implement processRound() orchestrating discovery filtering, oracle pre-checks, profitability, ranking, and bounded concurrent claim+execute workers
- [ ] Return accurate RoundSummary counts (processed, selected, skipped breakdown, errors, totalNetProfit, durationMs)
- [ ] Verify roundBudget, selection, ranking, and determinism Vitest suites pass against the real processRound implementation

## Files

- `examples/keeper-bot-v2/src/loop.ts`
- `examples/keeper-bot-v2/src/ranking.ts`
- `examples/keeper-bot-v2/test/roundBudget.test.ts`
- `examples/keeper-bot-v2/test/selection.test.ts`
