---
title: "fix(sdk-ts): fix inverted VoteType discriminants to match governance contract"
labels: [ts-sdk, bug, correctness, good-first-issue]
epic: E28
wave: 8
depends_on: []
---

## Summary

VoteType in packages/sdk-ts/src/governance/types.ts defines For = 0 and Against = 1, which is the exact opposite of contracts/governance/src/lib.rs::VoteChoice where Against = 0, For = 1, and Abstain = 2. Fix VoteType discriminants so GovernanceClient.vote does not cast inverted votes on-chain.

## Acceptance criteria

- [ ] VoteType enum in packages/sdk-ts/src/governance/types.ts sets Against = 0, For = 1, and Abstain = 2.
- [ ] GovernanceClient.vote encodes VoteType.For as u32(1) and VoteType.Against as u32(0).
- [ ] Unit tests in packages/sdk-ts/test/governance.test.ts assert exact ScVal u32 discriminants for all three VoteType variants against the contract ABI.

## Files

- `packages/sdk-ts/src/governance/types.ts`
- `packages/sdk-ts/src/governance/client.ts`
- `packages/sdk-ts/test/governance.test.ts`
