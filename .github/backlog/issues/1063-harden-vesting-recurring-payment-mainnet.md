---
title: "feat(examples): harden vesting-release and recurring-payment examples for v7 mainnet"
labels: [ts-sdk, enhancement, testing, good-first-issue]
epic: E36
wave: 10
depends_on: [1051, 1055]
---

## Summary

examples/vesting-release/src/vesting.ts and examples/recurring-payment/src/subscription.ts automate scheduled token payouts. Update both examples to use v7 SDK builders, TimeWindowCondition scheduling, retry-safe submission, and updated mainnet parameter defaults.

## Acceptance criteria

- [ ] Both examples build and pass unit tests against the v7 TypeScript SDK
- [ ] Task registration calls pass explicit verifier and condition arguments with mainnet-viable reward floors
- [ ] README walkthroughs clearly separate testnet dry-runs from mainnet execution flags

## Files

- `examples/vesting-release/src/vesting.ts`
- `examples/recurring-payment/src/subscription.ts`
- `examples/vesting-release/package.json`
- `examples/recurring-payment/package.json`
