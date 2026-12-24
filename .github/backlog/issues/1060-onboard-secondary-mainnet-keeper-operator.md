---
title: "ops(mainnet): onboard and verify secondary independent mainnet keeper operator"
labels: [keeper-bot, observability, docs, intermediate]
epic: E36
wave: 10
depends_on: [1059]
---

## Summary

To avoid single-operator liveness risk at mainnet launch, a second independent operator must run separate infrastructure, distinct RPC upstream providers, and isolated signing custody. Complete onboarding verification for the secondary keeper operator and confirm zero shared failure domains with the primary operator.

## Acceptance criteria

- [ ] Secondary operator runs on separate hosting and RPC provider infrastructure with its own funded mainnet keypair
- [ ] Bounded fee ceilings and alert routing are verified identically to operator readiness standards
- [ ] Both operators' public addresses and testnet execution histories are documented in readiness evidence

## Files

- `docs/MAINNET_READINESS.md`
- `docs/OPERATING_KEEPER_BOT_V2.md`
- `examples/keeper-bot-v2/src/accounts.ts`
