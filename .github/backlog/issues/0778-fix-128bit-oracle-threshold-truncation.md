---
title: "fix(bot-v2): decode full 16-byte 128-bit oracle price threshold in loop.ts without truncation"
labels: [keeper-bot, oracle, bug, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

Fix decodeOraclePriceThresholdCondition in examples/keeper-bot-v2/src/loop.ts which reads only the lower 8 bytes via calldata.readBigInt64BE(thresholdOffset + 8) for a 16-byte big-endian i128 threshold. Silently discarding the upper 8 bytes corrupts any threshold exceeding 64-bit signed range or carrying negative sign extension.

## Acceptance criteria

- [ ] Decode the full 16-byte signed two's-complement big-endian i128 starting at thresholdOffset using both high and low 64-bit halves
- [ ] Add unit tests in test/loop-oracle.test.ts covering values above 2^63-1 and negative i128 encodings

## Files

- `examples/keeper-bot-v2/src/loop.ts`
- `examples/keeper-bot-v2/test/loop-oracle.test.ts`
