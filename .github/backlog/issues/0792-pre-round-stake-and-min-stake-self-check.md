---
title: "feat(bot-v2): add pre-round keeper stake vs min_stake self-check and alerting"
labels: [keeper-bot, staking, correctness, intermediate]
epic: E27
wave: 7
depends_on: [0783]
---

## Summary

Check each AccountPool signing account's on-chain keeper stake against KeeperRegistry::get_min_stake before submitting claims in runRound(). Submitting claim_task while under-staked wastes fees on KeeperError::MinStakeNotMet (#29) rejections.

## Acceptance criteria

- [ ] Query each account's stake and registry min_stake in runRound() and temporarily exclude under-staked accounts from claim dispatch
- [ ] Emit structured warning logs, Prometheus gauge, and AlertManager notification when any active keeper account drops below min_stake
- [ ] Unit tests verify under-staked accounts pause claiming without crashing healthy accounts in the pool

## Files

- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/accounts.ts`
- `examples/keeper-bot-v2/src/alerts.ts`
