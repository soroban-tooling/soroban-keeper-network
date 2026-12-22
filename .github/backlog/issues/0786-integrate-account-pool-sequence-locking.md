---
title: "feat(bot-v2): build multi-account Soroban transaction pool with per-account sequence locking"
labels: [keeper-bot, enhancement, performance, advanced]
epic: E27
wave: 7
depends_on: []
---

## Summary

Create a transaction submission pool wired to AccountPool (examples/keeper-bot-v2/src/accounts.ts) with per-account async mutexes and local sequence-number caching so concurrent workers using distinct signing accounts execute in parallel without sequence collisions.

## Acceptance criteria

- [ ] Acquire a signing account from AccountPool and serialize only transactions sharing the same publicKey via per-account sequence lock
- [ ] Always release acquired AccountPool slots in a finally block and resync account sequence on tx_bad_seq responses
- [ ] Tests confirm two concurrent workers using a 2-key AccountPool submit without serializing on one another

## Files

- `examples/keeper-bot-v2/src/accounts.ts`
- `examples/keeper-bot-v2/src/tx_pool.ts`
