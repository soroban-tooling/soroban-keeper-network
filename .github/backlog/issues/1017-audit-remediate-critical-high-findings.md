---
title: "fix(contract): remediate Critical and High audit findings with regression tests"
labels: [security, contract, bug, advanced]
epic: E34
wave: 9
depends_on: [1016]
---

## Summary

All Critical and High severity findings surfaced by the external smart-contract audit must be resolved in contract source before mainnet readiness can proceed. Implement the fixes across affected contract modules and add dedicated unit, invariant, and fuzz regression tests proving each exploit path is closed.

## Acceptance criteria

- [ ] Zero Critical or High audit findings remain open in the remediation tracker
- [ ] Every fix includes a failing-before/passing-after regression test in the relevant contract test suite
- [ ] All money invariants I-1 through I-11 and treasury conservation tests pass without regression

## Files

- `contracts/keeper-registry/src/task.rs`
- `contracts/keeper-registry/src/staking.rs`
- `contracts/treasury/src/distribution.rs`
- `contracts/governance/src/lib.rs`
