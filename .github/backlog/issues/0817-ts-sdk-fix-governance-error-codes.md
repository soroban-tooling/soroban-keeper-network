---
title: "fix(sdk-ts): align GovernanceErrorCode enum discriminants with all 17 contract variants"
labels: [ts-sdk, bug, correctness, intermediate]
epic: E28
wave: 8
depends_on: []
---

## Summary

GovernanceErrorCode in packages/sdk-ts/src/governance/errors.ts only defines 8 variants with scrambled discriminants (e.g. NotInitialized = 3 instead of 2, ProposalNotFound = 4 instead of 5, RegistryCallFailed = 8 instead of 14). Replace the enum with all 17 variants (1 through 17) matching contracts/governance/src/lib.rs::GovernanceError exactly.

## Acceptance criteria

- [ ] GovernanceErrorCode defines all 17 variants from AlreadyInitialized = 1 through InsufficientVotingPower = 17 matching contracts/governance/src/lib.rs.
- [ ] decodeGovernanceErrorCode and toGovernanceError map simulation and diagnostic error codes 1..17 to the right GovernanceContractError.codeName.
- [ ] Unit tests in packages/sdk-ts/test/governance.test.ts verify every discriminant 1..17 decodes to its exact contract variant name.

## Files

- `packages/sdk-ts/src/governance/errors.ts`
- `packages/sdk-ts/test/governance.test.ts`
