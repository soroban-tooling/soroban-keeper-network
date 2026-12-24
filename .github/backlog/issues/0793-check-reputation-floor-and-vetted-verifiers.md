---
title: "feat(bot-v2): check keeper reputation floor and vetted-verifier policy before claiming"
labels: [keeper-bot, security, enhancement, intermediate]
epic: E27
wave: 7
depends_on: [0724, 0782]
---

## Summary

Honor the registry's reputation floor and advisory is_vetted_verifier signal in KeeperBotV2 candidate filtering. Operators can configure whether to skip unvetted verifiers or require higher profit margins and dry-run simulation on unvetted verifier contracts.

## Acceptance criteria

- [ ] Add vettedVerifierPolicy (allow | require_simulation | skip_unvetted) configuration option in src/config.ts
- [ ] Query is_vetted_verifier for tasks with Task.verifier and enforce configured policy prior to claim_task
- [ ] Skip rounds gracefully with alert when an account's on-chain reputation falls below the registry's reputation floor

## Files

- `examples/keeper-bot-v2/src/config.ts`
- `examples/keeper-bot-v2/src/loop.ts`
- `examples/keeper-bot-v2/src/index.ts`
