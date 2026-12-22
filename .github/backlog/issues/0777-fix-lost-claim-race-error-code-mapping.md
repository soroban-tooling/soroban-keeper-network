---
title: "fix(bot-v2): map lost claim races to InvalidTaskStatus (#5) and LockPeriodActive (#9) instead of Unauthorized (#2)"
labels: [keeper-bot, bug, correctness, good-first-issue]
epic: E27
wave: 7
depends_on: [0771]
---

## Summary

Fix isLostClaimRaceError in keeper-bot-v2 which currently matches contract error #2 (KeeperError::Unauthorized in contracts/keeper-registry/src/errors.rs) instead of #5 (InvalidTaskStatus) and #9 (LockPeriodActive). Misclassifying Unauthorized as a harmless lost claim race hides real authorization failures while classifying actual lost claims as unexpected errors.

## Acceptance criteria

- [ ] Match contract error codes #5 (InvalidTaskStatus) and #9 (LockPeriodActive) as lost claim race errors in src/loop.ts
- [ ] Classify contract error #2 (Unauthorized) as a permanent fatal/auth error rather than a lost claim race
- [ ] Update competition tests to assert #5/#9 trigger lost_claim_race skip while #2 increments error metrics

## Files

- `examples/keeper-bot-v2/src/loop.ts`
- `examples/keeper-bot-v2/test/competition.test.js`
- `contracts/keeper-registry/src/errors.rs`
