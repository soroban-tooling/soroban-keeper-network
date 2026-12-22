---
title: "docs(economics): model mainnet fee_bps and min_reward under XLM fee stress"
labels: [contract, docs, enhancement, intermediate]
epic: E36
wave: 10
depends_on: [1054]
---

## Summary

docs/ECONOMICS.md documents split_reward mechanics and baseline estimates but does not specify final mainnet launch values for fee_bps and min_reward under congested Soroban inclusion fees. Perform quantitative stress modeling across task sizes and verifier resource costs to lock in launch parameters.

## Acceptance criteria

- [ ] docs/ECONOMICS.md adds a quantitative mainnet parameter table for fee_bps and min_reward with sensitivity analysis under 5x and 10x Soroban fee spikes
- [ ] Recommended min_reward sits well above both the dust threshold ceil(10_000 / fee_bps) and worst-case claim+execute+verifier gas
- [ ] Worked reward-sizing example reflects the finalized mainnet launch parameters

## Files

- `docs/ECONOMICS.md`
- `contracts/keeper-registry/src/internal.rs`
- `examples/keeper-bot-v2/src/profitability.ts`
