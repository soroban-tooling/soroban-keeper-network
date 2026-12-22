---
title: "docs(runbooks): author and sign off key-rotation and keeper-drain runbooks"
labels: [docs, security, staking, intermediate]
epic: E37
wave: 10
depends_on: [1038, 1069]
---

## Summary

Operational readiness requires dedicated runbooks for rotating compromised or aging keys and gracefully draining a keeper node prior to maintenance or decommissioning. Author and review docs/runbooks/key-rotation.md and docs/runbooks/keeper-drain.md covering multisig signer rotation, keeper key replacement, unbonding, and reward sweeps.

## Acceptance criteria

- [ ] docs/runbooks/key-rotation.md covers both Stellar multisig admin signer rotation and keeper-bot-v2 signing key rollover without downtime
- [ ] docs/runbooks/keeper-drain.md details halting new claims, settling pending executions, initiate_unbond, withdraw_stake, and withdraw_rewards
- [ ] Both runbooks carry reviewer sign-off and resolve cleanly in docs/MAINNET_READINESS.md

## Files

- `docs/runbooks/key-rotation.md`
- `docs/runbooks/keeper-drain.md`
- `docs/MAINNET_READINESS.md`
