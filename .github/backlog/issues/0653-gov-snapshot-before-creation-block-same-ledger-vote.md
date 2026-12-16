---
title: "fix(governance): snapshot voting power at created_at - 1 to block same-ledger double voting"
labels: [contract, bug, security, advanced]
epic: E24
wave: 6
depends_on: []
---

## Summary

In contracts/governance/src/lib.rs, create_proposal sets proposal.created_at = current_ledger and vote reads balance_at(&voter, proposal.created_at). Because GovernanceToken::set_balance overwrites checkpoints within the same ledger sequence, an attacker can vote, transfer their KPRS to a sybil account in the same ledger, and vote again with the same tokens, multiplying voting weight arbitrarily.

## Acceptance criteria

- [ ] Proposal stores snapshot_ledger = current_ledger.saturating_sub(1) (or rejects proposal creation at ledger 0) and vote calls internal_get_voting_power_at(&env, &voter, snapshot_ledger).
- [ ] vote rejects calls where current_ledger as u64 <= proposal.created_at so tokens cannot change checkpoints in the snapshot ledger.
- [ ] Regression test in contracts/governance/src/test.rs proves transferring tokens and voting from a second account in the same ledger as proposal creation yields zero voting power or is rejected.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
