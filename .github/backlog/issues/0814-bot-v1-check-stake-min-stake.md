---
title: "fix(keeper-bot): update checkStake to query min_stake and handle MinStakeNotMet"
labels: [keeper-bot, staking, bug, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

checkStake in examples/keeper-bot/index.js still contains stale comments claiming the contract enforces no minimum stake and only deposits AUTO_STAKE_AMOUNT once when stake === 0n. Update checkStake to read the contract's min_stake view, top up stake up to max(min_stake, autoStakeAmount) within autoStakeCeiling when AUTO_STAKE_ENABLED=true, and flag insufficient stake before claim attempts.

## Acceptance criteria

- [ ] checkStake reads min_stake alongside keeper_stake (falling back to 0n if the view is absent on legacy deployments).
- [ ] When keeper_stake < min_stake and AUTO_STAKE_ENABLED=true, checkStake deposits the shortfall (bounded by AUTO_STAKE_CEILING) and logs an actionable warning if the ceiling prevents meeting min_stake.
- [ ] keeperLoop skips claim attempts (or records a dedicated skip reason) when stake is below min_stake and handles MinStakeNotMet (#29) as a permanent per-round condition without noisy retries.
- [ ] Unit tests verify auto-top-up, ceiling enforcement, and MinStakeNotMet handling.

## Files

- `examples/keeper-bot/index.js`
- `examples/keeper-bot/test/events.test.js`
