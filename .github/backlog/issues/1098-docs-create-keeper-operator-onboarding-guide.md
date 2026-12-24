---
title: "docs(launch): create independent keeper operator mainnet onboarding guide"
labels: [docs, keeper-bot, staking, good-first-issue]
epic: E37
wave: 10
depends_on: [1059, 1085]
---

## Summary

New independent keeper operators joining after mainnet launch need a single entry-point guide summarizing hardware/RPC prerequisites, staking, bot hardening, and profitability tuning. Create docs/KEEPER_ONBOARDING.md synthesizing operational lessons from the primary and secondary operator onboardings.

## Acceptance criteria

- [ ] docs/KEEPER_ONBOARDING.md walks through key custody, XLM funding, stake_deposit, bounded fee ceilings, and Prometheus alerting
- [ ] References docs/OPERATING_KEEPER_BOT_V2.md, docs/STAKING_GUIDE.md, and docs/runbooks/keeper-drain.md
- [ ] Zero unresolved placeholders or outdated testnet-only instructions remain

## Files

- `docs/KEEPER_ONBOARDING.md`
- `docs/OPERATING_KEEPER_BOT_V2.md`
- `docs/STAKING_GUIDE.md`
