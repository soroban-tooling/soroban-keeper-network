---
title: "test(bot-v2): add multi-account sequence-locking and concurrency stress tests"
labels: [keeper-bot, testing, performance, intermediate]
epic: E27
wave: 7
depends_on: [0780, 0786, 0789]
---

## Summary

Add concurrency stress tests in examples/keeper-bot-v2/src/accounts.test.ts and test/performance.test.ts validating that multi-account transaction pooling handles parallel candidate execution, tx_bad_seq recovery, and atomic spend-ceiling enforcement cleanly.

## Acceptance criteria

- [ ] Verify 100 concurrent tasks across a 4-account AccountPool never issue overlapping sequence numbers on the same key
- [ ] Verify spend ceiling holds strictly under concurrent failures and lost claim races
- [ ] Verify benchmark suite passes latency and throughput expectations in test/performance.test.ts

## Files

- `examples/keeper-bot-v2/src/accounts.test.ts`
- `examples/keeper-bot-v2/test/performance.test.ts`
- `examples/keeper-bot-v2/test/largeSet.test.ts`
