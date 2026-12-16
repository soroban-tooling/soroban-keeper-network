---
title: "fix(sdk-ts): sync GovernableAction enum variants and rename PauseRegistry/UnpauseRegistry"
labels: [ts-sdk, bug, correctness, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

GovernableAction in packages/sdk-ts/src/governance/types.ts and scval.ts only supports 5 actions and uses Pause/Unpause instead of PauseRegistry/UnpauseRegistry, missing treasury, meta-governance, and WASM upgrade actions from contracts/governance/src/lib.rs. Add all 16 GovernableAction variants and fix ScVal encoding and decoding for unit and tuple variants.

## Acceptance criteria

- [ ] GovernableAction includes all 16 contract variants: SetFeeBps, SetMinReward, SetReputationFloor, PauseRegistry, UnpauseRegistry, AddTreasuryRecipient, RemoveTreasuryRecipient, UpdateTreasuryShares, PauseTreasury, UnpauseTreasury, SetVotingPeriod, SetTimelockDelay, SetQuorumBps, SetProposalThreshold, UpgradeRegistry, and UpgradeTreasury.
- [ ] actionToScVal and decodeAction round-trip every variant including multi-field tuples (AddTreasuryRecipient, UpdateTreasuryShares) and 32-byte BytesN hashes (UpgradeRegistry, UpgradeTreasury).
- [ ] Invalid 32-byte hash lengths or out-of-range u32/i128 parameters throw GovernanceSdkError locally.

## Files

- `packages/sdk-ts/src/governance/types.ts`
- `packages/sdk-ts/src/governance/scval.ts`
- `packages/sdk-ts/test/governance.test.ts`
