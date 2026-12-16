---
title: "feat(sdk-ts): decode staking, unbonding, and slashing registry events in events.ts"
labels: [ts-sdk, staking, enhancement, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

packages/sdk-ts/src/events.ts currently decodes only 6 task-lifecycle events and returns Unknown for all staking and slashing events emitted by contracts/keeper-registry/src/events.rs. Add typed event interfaces, topic constants, and decoders for StakeDeposited, UnbondInitiated, StakeWithdrawn, Slashed, SlashAppealRaised, and SlashAppealResolved.

## Acceptance criteria

- [ ] events.ts exports topic constants and decoders for stkdep:stake, unbond:stake, stkwd:stake, slash:stake, appeal:stake, and resolve:stake.
- [ ] Decoded events carry typed fields matching contracts/keeper-registry/src/events.rs (including bigint amounts, u64 slashId, u32 unlockLedger, Symbol reason, and boolean upheld).
- [ ] src/events.test.ts verifies round-trip decoding for every staking and slashing event shape.

## Files

- `packages/sdk-ts/src/events.ts`
- `packages/sdk-ts/src/events.test.ts`
- `packages/sdk-ts/src/index.ts`
