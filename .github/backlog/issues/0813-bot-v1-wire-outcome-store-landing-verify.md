---
title: "feat(keeper-bot): wire OutcomeStore and verifyOnChainLanding into keeperLoop"
labels: [keeper-bot, correctness, observability, intermediate]
epic: E27
wave: 7
depends_on: [0810]
---

## Summary

examples/keeper-bot/index.js imports and re-exports OutcomeStore, isAmbiguousTimeoutError, and verifyOnChainLanding from src/state/outcomes.js, but never instantiates or calls them inside keeperLoop. Persist pending claim/execute actions to OutcomeStore before submission and reconcile ambiguous timeout failures via verifyOnChainLanding so the bot never double-claims or loses track of landed transactions.

## Acceptance criteria

- [ ] keeperLoop records pending Claim and Execute entries in OutcomeStore before submitting transactions and marks them confirmed or failed upon completion.
- [ ] When claimTask or executeTask throws an error matching isAmbiguousTimeoutError, the bot queries verifyOnChainLanding before retrying or moving to the next round.
- [ ] Startup recovery reconciles any lingering pending outcomes from previous runs via OutcomeStore.
- [ ] Tests in examples/keeper-bot/test/outcomes.test.js cover timeout-then-landed reconciliation during keeperLoop.

## Files

- `examples/keeper-bot/index.js`
- `examples/keeper-bot/src/state/outcomes.js`
- `examples/keeper-bot/test/outcomes.test.js`
