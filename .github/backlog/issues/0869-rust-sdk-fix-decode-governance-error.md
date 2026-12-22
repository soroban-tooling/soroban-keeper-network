---
title: "fix(rust-sdk): replace Debug substring matching in decode_governance_error with typed discriminant decoding"
labels: [rust-sdk, bug, correctness, intermediate]
epic: E29
wave: 8
depends_on: []
---

## Summary

decode_governance_error in rust-sdk/src/governance_client.rs performs brittle Debug-string substring checks for only 8 variants and fails to match the other 9 variants of GovernanceError (such as InsufficientProposerBalance, InvalidParameterValue, VotingEnded, VotingStillActive, AlreadyVoted, QuorumNotMet, PassingThresholdNotMet, ArithmeticOverflow, InsufficientVotingPower), plus uses stale variant names. Replace substring checks with typed ContractError discriminant extraction covering all 17 GovernanceError variants.

## Acceptance criteria

- [ ] GovernanceError decoding covers all 17 variants (codes 1..=17) in contracts/governance/src/lib.rs without relying on incomplete substring if/else chains.
- [ ] GovernanceClient preserves typed GovernanceError (or parses Contract(Error::from_contract_error(code))) directly via try_from.
- [ ] Tests in rust-sdk/tests/governance_client_tests.rs verify all 17 GovernanceError variants decode accurately.

## Files

- `rust-sdk/src/governance_client.rs`
- `rust-sdk/tests/governance_client_tests.rs`
