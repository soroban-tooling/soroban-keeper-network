---
title: "test(governance): verify vote ledger boundaries and non-active proposal rejection"
labels: [contract, testing, correctness, intermediate]
epic: E24
wave: 6
depends_on: [0653, 0663]
---

## Summary

With snapshot_ledger = created_at - 1 and strict current_ledger > created_at voting gates, boundary behavior at created_at, created_at + 1, voting_end, voting_end + 1, and Cancelled/Queued/Executed statuses must be tested exhaustively in contracts/governance/src/test.rs.

## Acceptance criteria

- [ ] Tests confirm vote fails at current_ledger == proposal.created_at and succeeds at created_at + 1.
- [ ] Tests confirm vote succeeds at current_ledger == proposal.voting_end and fails with VotingEnded at voting_end + 1.
- [ ] Tests confirm vote fails on Cancelled, Passed, Defeated, Queued, and Executed proposals.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
