---
title: "docs(economics): model mainnet min_stake, unbond_delay, and slash sizing"
labels: [staking, docs, security, advanced]
epic: E36
wave: 10
depends_on: [1055]
---

## Summary

Mainnet staking must deter task-claim griefing and verifier manipulation without creating prohibitive capital barriers for independent keeper operators. Quantify cost-of-attack versus keeper ROI in docs/ECONOMICS.md and docs/STAKING_DESIGN.md to finalize launch min_stake, unbond delay ledgers, and slash penalty tiers.

## Acceptance criteria

- [ ] docs/ECONOMICS.md and docs/STAKING_DESIGN.md justify exact mainnet min_stake and unbond_delay_ledgers values mathematically
- [ ] Analysis confirms slashable stake exceeds maximum profit from stalling or griefing high-value tasks within MAX_LOCK_LEDGERS
- [ ] Launch staking parameters are aligned with keeper operator onboarding capital requirements

## Files

- `docs/ECONOMICS.md`
- `docs/STAKING_DESIGN.md`
- `contracts/keeper-registry/src/staking.rs`
