---
title: "test(treasury): verify reentrancy safety on distribute_balance and withdraw"
labels: [contract, testing, security, intermediate]
epic: E23
wave: 6
depends_on: [0606]
---

## Summary

contracts/treasury/src/test/reentrancy.rs tests reentrancy against Treasury::distribute and withdraw, but must also prove that a malicious token invoked during withdraw cannot re-enter distribute_balance or withdraw to double-credit or double-spend TotalUnwithdrawn.

## Acceptance criteria

- [ ] contracts/treasury/src/mocks.rs and test/reentrancy.rs simulate a callback token attempting nested withdraw and distribute_balance calls mid-transfer.
- [ ] Nested withdraw fails with NoRewardsAvailable because RecipientBalance and TotalUnwithdrawn are updated before reward_token.transfer.
- [ ] TotalUnwithdrawn and token balance invariants remain exact after reentrant attempts.

## Files

- `contracts/treasury/src/test/reentrancy.rs`
- `contracts/treasury/src/mocks.rs`
- `contracts/treasury/src/distribution.rs`
