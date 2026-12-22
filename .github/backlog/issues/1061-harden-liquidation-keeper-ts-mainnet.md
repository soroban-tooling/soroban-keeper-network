---
title: "feat(examples): harden liquidation-keeper-ts for v7 SDK and mainnet Reflector feeds"
labels: [ts-sdk, oracle, enhancement, intermediate]
epic: E36
wave: 10
depends_on: [1051, 1055]
---

## Summary

examples/liquidation-keeper-ts/src/liquidation-keeper.ts demonstrates automated DeFi liquidation scheduling via the TS SDK. Update it for v7 register_task ABI (including condition attachment), mainnet Reflector oracle feed addresses, fee-grossed reward calculation, and unit/mock tests.

## Acceptance criteria

- [ ] examples/liquidation-keeper-ts compiles cleanly against the release-candidate @soroban-keeper-network/sdk
- [ ] Mainnet and testnet Reflector contract addresses and asset symbols are configurable via environment without hardcoded stale defaults
- [ ] All unit tests and linting in examples/liquidation-keeper-ts pass cleanly

## Files

- `examples/liquidation-keeper-ts/src/liquidation-keeper.ts`
- `examples/liquidation-keeper-ts/package.json`
- `examples/liquidation-keeper-ts/README.md`
