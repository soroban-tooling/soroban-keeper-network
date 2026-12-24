---
title: "feat(governance): add staking, dispute, and sweep_fees GovernableAction variants"
labels: [contract, staking, enhancement, advanced]
epic: E24
wave: 6
depends_on: [0658]
---

## Summary

Once GovernanceContract becomes KeeperRegistry admin, admin-only E06 staking and dispute entry points (slash, resolve_slash_appeal, resolve_execution_dispute, set_min_stake, set_dispute_window, sweep_fees) cannot be called because GovernableAction lacks variants for them. Add and wire all six actions in GovernanceContract.

## Acceptance criteria

- [ ] GovernableAction adds Slash(Address, i128, Symbol, Address), ResolveSlashAppeal(u64, bool), ResolveExecutionDispute(u64, bool), SetMinStake(i128), SetDisputeWindow(u32), and SweepFees(Address, i128).
- [ ] execute_proposal dispatches each variant to the corresponding KeeperRegistry entry point.
- [ ] Integration tests in contracts/governance/src/test.rs exercise governance-controlled slashing, dispute resolution, min_stake, dispute_window, and sweep_fees.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
