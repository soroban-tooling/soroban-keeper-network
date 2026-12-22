---
title: "feat(ts-sdk): update governance client for treasury arg, cancel_proposal, and new actions"
labels: [ts-sdk, enhancement, intermediate]
epic: E24
wave: 6
depends_on: [0657, 0661, 0662, 0663, 0667]
---

## Summary

packages/sdk-ts/src/governance/ encodes the old GovernableAction enum and 3-arg initialize signature, and lacks cancelProposal and acceptRegistryAdmin/acceptTreasuryAdmin bindings. Update the TypeScript governance client, ScVal encoders, types, and tests.

## Acceptance criteria

- [ ] packages/sdk-ts/src/governance/types.ts and scval.ts support all new GovernableAction variants.
- [ ] packages/sdk-ts/src/governance/client.ts exposes cancelProposal, treasury(), acceptRegistryAdmin, acceptTreasuryAdmin, and Option-returning views.
- [ ] packages/sdk-ts/test/governance.test.ts passes with updated encoding and response assertions.

## Files

- `packages/sdk-ts/src/governance/client.ts`
- `packages/sdk-ts/src/governance/types.ts`
- `packages/sdk-ts/src/governance/scval.ts`
- `packages/sdk-ts/test/governance.test.ts`
