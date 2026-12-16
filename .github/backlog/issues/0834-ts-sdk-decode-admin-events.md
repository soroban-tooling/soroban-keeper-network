---
title: "feat(sdk-ts): decode all registry admin configuration events in events.ts"
labels: [ts-sdk, enhancement, intermediate]
epic: E28
wave: 8
depends_on: [0833]
---

## Summary

None of the registry's admin events in contracts/keeper-registry/src/events.rs are decoded by packages/sdk-ts/src/events.ts. Add decoders and topic constants for Paused, FeeUpdated, AdminTransferred, MinRewardUpdated, FeesSwept, Initialized, Upgraded, MinStakeUpdated, DisputeWindowUpdated, and ReputationFloorUpdated.

## Acceptance criteria

- [ ] events.ts decodes paused:admin, fee:admin, admin:xfer, minrwd:admin, sweep:admin, init:admin, upgrade:admin, minstk:admin, disptwin:admin, and repfloor:admin.
- [ ] Upgraded decodes newWasmHash as Uint8Array (32 bytes) and numeric/bigint types match SDK conventions.
- [ ] decodeTaskEvent / decodeRegistryEvent maintains backward-compatible TaskEvent exports while offering full RegistryEvent discrimination.

## Files

- `packages/sdk-ts/src/events.ts`
- `packages/sdk-ts/src/events.test.ts`
- `packages/sdk-ts/src/index.ts`
