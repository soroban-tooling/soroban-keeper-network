---
title: "feat(sdk-ts): add typed Treasury event decoders in treasury/events.ts"
labels: [ts-sdk, enhancement, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

packages/sdk-ts/src/treasury/ provides TreasuryClient but has no event decoder module matching contracts/treasury/src/events.rs. Add src/treasury/events.ts decoding all 10 treasury events (Initialized, RecipientAdded, RecipientRemoved, RecipientSharesUpdated, Distributed, DistributionTotal, Withdrawn, Paused, AdminTransferred, Upgraded).

## Acceptance criteria

- [ ] decodeTreasuryEvent handles all 10 topic pairs from contracts/treasury/src/events.rs and returns { type: 'Unknown', topic } for unrecognized or malformed payloads.
- [ ] DistributionTotal decodes requested, credited, and the Vec<(Address, i128)> breakdown array cleanly.
- [ ] Exports are added to src/treasury/index.ts and verified with unit tests in test/treasury.test.ts.

## Files

- `packages/sdk-ts/src/treasury/events.ts`
- `packages/sdk-ts/src/treasury/index.ts`
- `packages/sdk-ts/test/treasury.test.ts`
