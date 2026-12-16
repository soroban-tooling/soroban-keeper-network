---
title: "fix(governance): validate parameter bounds for all new GovernableAction variants"
labels: [contract, security, correctness, intermediate]
epic: E24
wave: 6
depends_on: [0661, 0662]
---

## Summary

internal_validate_action in contracts/governance/src/lib.rs rejects invalid parameter proposals at create_proposal time so voters do not waste gas on proposals guaranteed to fail execution. Add strict validation for Slash, SetMinStake, SetDisputeWindow, SweepFees, and admin transfer actions.

## Acceptance criteria

- [ ] internal_validate_action rejects Slash(amount <= 0), SweepFees(amount <= 0 or treasury == registry/token), SetMinStake(min < 0), and SetDisputeWindow(ledgers > MAX_EXECUTION_DISPUTE_WINDOW_LEDGERS) with InvalidParameterValue.
- [ ] AddTreasuryRecipient and UpdateTreasuryShares validate bounds consistent with Treasury constants.
- [ ] Unit tests cover valid and invalid boundary inputs for every GovernableAction variant.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/internal.rs`
- `contracts/governance/src/test.rs`
