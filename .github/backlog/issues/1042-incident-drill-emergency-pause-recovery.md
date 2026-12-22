---
title: "ops(drill): execute and document multisig emergency pause and recovery drill on v7"
labels: [security, contract, observability, intermediate]
epic: E35
wave: 10
depends_on: [1033]
---

## Summary

Re-run the emergency pause drill against the post-audit v7 KeeperRegistry and Treasury under multisig admin control, extending the earlier single-key pause drill in incidents/drills/. Verify pause blocks new exposure, allows I-6 withdrawals and unbonding, and cleanly unpauses.

## Acceptance criteria

- [ ] incidents/drills/emergency-pause-recovery.md records multisig pause/unpause tx hashes and T+ timestamps
- [ ] All blocked v7 write calls fail with Paused while cancel_task, expire_task, withdraw_rewards, and withdraw_stake succeed
- [ ] Keeper bots pause task claims automatically and resume normal execution immediately after unpause

## Files

- `incidents/drills/emergency-pause-recovery.md`
- `docs/runbooks/contract-paused.md`
- `incidents/DRILL_SUMMARY.md`
