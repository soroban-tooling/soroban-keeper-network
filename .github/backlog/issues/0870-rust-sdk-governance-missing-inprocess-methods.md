---
title: "feat(rust-sdk): add tallies, vote queries, threshold checks, and accept_admin to GovernanceClient"
labels: [rust-sdk, enhancement, good-first-issue]
epic: E29
wave: 8
depends_on: []
---

## Summary

GovernanceClient in rust-sdk/src/governance_client.rs omits several views and entry points from contracts/governance/src/lib.rs, including get_tallies, has_voted, get_vote, get_remaining_delay, is_executable, is_quorum_met, is_passing_threshold_met, get_proposal_status, proposal_count, accept_admin, and config getters. Add typed wrappers for all of them.

## Acceptance criteria

- [ ] GovernanceClient exposes accept_admin, get_tallies, has_voted, get_vote, get_remaining_delay, is_executable, is_quorum_met, is_passing_threshold_met, get_proposal_status, get_voting_power_at, proposal_count, proposal_threshold, voting_period, timelock_delay, quorum_bps, total_token_supply, and quorum_threshold.
- [ ] Tests in rust-sdk/tests/governance_client_tests.rs exercise every newly added method including accept_admin registry migration.

## Files

- `rust-sdk/src/governance_client.rs`
- `rust-sdk/tests/governance_client_tests.rs`
