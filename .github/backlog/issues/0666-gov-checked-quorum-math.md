---
title: "fix(governance): use checked multiplication in quorum_threshold"
labels: [contract, bug, security, good-first-issue]
epic: E24
wave: 6
depends_on: [0652]
---

## Summary

GovernanceContract::quorum_threshold in contracts/governance/src/lib.rs evaluates (total_supply * bps) / 10_000 using unchecked i128 multiplication. While 100M * 10^7 * 2_000 fits in i128, arbitrary supply values or future parameter changes could overflow and trap evaluate_proposal or get_proposal_status.

## Acceptance criteria

- [ ] quorum_threshold uses checked_mul (or U256) and returns Result<i128, GovernanceError> with ArithmeticOverflow on overflow.
- [ ] evaluate_proposal, is_quorum_met, and get_proposal_status propagate the Result cleanly.
- [ ] contracts/governance/src/test.rs and fuzz/fuzz_targets/governance.rs verify checked quorum behavior near i128::MAX.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
