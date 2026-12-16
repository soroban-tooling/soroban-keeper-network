---
title: "fix(keeper-bot): pass options object to client.invoke on expire_task and withdraw_rewards"
labels: [keeper-bot, bug, correctness, good-first-issue]
epic: E27
wave: 7
depends_on: []
---

## Summary

In examples/keeper-bot/index.js, keeperLoop invokes client.invoke('expire_task', [...]) and client.invoke('withdraw_rewards', [...]) using two positional arguments, whereas KeeperRegistryClient.invoke expects a single options object { method, args, source }. Fix both call sites to pass the options object (or use client.expireTask / client.withdrawRewards) so stale task cleanup and reward withdrawals do not crash at runtime.

## Acceptance criteria

- [ ] keeperLoop calls client.expireTask / client.invoke({ method: 'expire_task', args: [...], source: keypair.publicKey() }) for expired pending tasks.
- [ ] Reward withdrawal uses client.withdrawRewards({ keeper: keypair.publicKey() }) or properly shaped client.invoke options and checks matured pending_reward entries when keeper_balance is zero.
- [ ] Unit tests in examples/keeper-bot/index.test.js assert the exact argument shape passed to client for both expiry and withdrawal.

## Files

- `examples/keeper-bot/index.js`
- `examples/keeper-bot/index.test.js`
