---
title: "feat(rust-sdk): add typed TreasuryEvent and GovernanceEvent decoders"
labels: [rust-sdk, enhancement, intermediate]
epic: E29
wave: 8
depends_on: [0861]
---

## Summary

rust-sdk provides clients for Treasury and Governance contracts but has no event decoders for either contract. Add decode_treasury_event and decode_governance_event covering every event emitted by contracts/treasury/src/events.rs and contracts/governance/src/events.rs & lib.rs.

## Acceptance criteria

- [ ] TreasuryEvent decodes all 10 treasury topic pairs (init:admin, radd:recip, rrm:recip, rshr:recip, dist:recip, dist:total, wdraw:recip, paused:admin, admin:xfer, upgrade:admin).
- [ ] GovernanceEvent decodes all governance events emitted in contracts/governance/src/lib.rs and events.rs (governance_initialized, proposal_created, vote_cast, proposal_passed, proposal_defeated, proposal_queued, proposal_executed, admin_migrated, and short-topic variants).
- [ ] Unit tests verify decoding against events produced in Soroban Env tests.

## Files

- `rust-sdk/src/events.rs`
- `rust-sdk/src/lib.rs`
- `rust-sdk/tests/treasury_client_tests.rs`
- `rust-sdk/tests/governance_client_tests.rs`
