---
title: "ops(mainnet): onboard and verify primary independent mainnet keeper operator"
labels: [keeper-bot, observability, docs, intermediate]
epic: E36
wave: 10
depends_on: [1054, 1056]
---

## Summary

docs/MAINNET_READINESS.md requires at least two independently operated keepers live and funded with bounded fee ceilings. Onboard the primary mainnet keeper operator, verify hardware/secret-manager custody, bounded fee configuration, testnet execution history, and private health telemetry.

## Acceptance criteria

- [ ] Primary operator public Stellar address is funded with XLM for gas and stake beyond launch min_stake
- [ ] keeper-bot-v2 config enforces bounded MAX_FEE_STROOPS, MIN_PROFIT_MARGIN_STROOPS, and redundant mainnet RPC URLs
- [ ] Public address, health endpoint check, and testnet track-record link are recorded for docs/MAINNET_READINESS.md

## Files

- `docs/MAINNET_READINESS.md`
- `docs/OPERATING_KEEPER_BOT_V2.md`
- `examples/keeper-bot-v2/src/fees.ts`
