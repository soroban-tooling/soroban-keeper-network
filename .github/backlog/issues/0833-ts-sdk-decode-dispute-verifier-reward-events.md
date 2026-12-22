---
title: "feat(sdk-ts): decode reward, verifier, dispute, and oracle condition registry events in events.ts"
labels: [ts-sdk, oracle, enhancement, intermediate]
epic: E28
wave: 8
depends_on: [0832]
---

## Summary

packages/sdk-ts/src/events.ts omits reward, verifier, execution-dispute, and oracle-condition events emitted by contracts/keeper-registry/src/events.rs. Add decoders for RewardsWithdrawn, RewardsFinalized, RewardIncreased, DeadlineExtended, VerificationFailed, VerifierAttached, VerifierUpdated, ExecutionDisputed, ExecutionDisputeResolved, and OraclePriceConditionSet.

## Acceptance criteria

- [ ] events.ts decodes wdraw:reward, finalize:reward, topup:task, extend:task, verfail:task, vattach:task, vupdate:task, exdisp:task, exresolv:task, and oracond:task.
- [ ] VerifierUpdated correctly decodes Option<Address> oldVerifier and newVerifier as optional strings.
- [ ] src/events.test.ts covers every new variant and verifies malformed tuples fall back to Unknown.

## Files

- `packages/sdk-ts/src/events.ts`
- `packages/sdk-ts/src/events.test.ts`
- `packages/sdk-ts/src/index.ts`
