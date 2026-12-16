---
title: "docs(governance): finalize KPRS distribution, vesting, quorum, and timelock parameters"
labels: [contract, docs, security, advanced]
epic: E36
wave: 10
depends_on: [1055]
---

## Summary

contracts/governance/src/constants.rs marks MIN_PROPOSAL_THRESHOLD as a placeholder for testing and docs/GOVERNANCE_TESTNET_REPORT.md notes mainnet parameters must be raised before launch. Finalize KPRS genesis supply, vesting cliff/duration schedules, quorum_bps, voting_period, timelock_delay, and proposal_threshold.

## Acceptance criteria

- [ ] docs/GOVERNANCE_DESIGN.md and contracts/governance/src/constants.rs record exact mainnet governance constants and rationale against governance capture
- [ ] KprsToken genesis allocation and VestingSchedule parameters are documented with non-circular conservation checks
- [ ] docs/GOVERNANCE_SECURITY_REVIEW.md open parameter items are closed and verified

## Files

- `docs/GOVERNANCE_DESIGN.md`
- `docs/GOVERNANCE_SECURITY_REVIEW.md`
- `contracts/governance/src/constants.rs`
- `contracts/governance-token/src/lib.rs`
