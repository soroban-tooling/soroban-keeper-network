---
title: "fix(governance): execute KeeperRegistry parameter and pause actions via cross-contract calls"
labels: [contract, bug, security, advanced]
epic: E24
wave: 6
depends_on: [0657]
---

## Summary

GovernanceContract::execute_proposal in contracts/governance/src/lib.rs contains a _ => {} catch-all arm that silently marks all KeeperRegistry proposals as Executed without ever invoking the registry contract. Wire SetFeeBps, SetMinReward, SetReputationFloor, PauseRegistry, and UnpauseRegistry to real cross-contract calls against DataKey::Registry.

## Acceptance criteria

- [ ] execute_proposal invokes set_fee_bps, set_min_reward, set_reputation_floor, pause, and unpause on DataKey::Registry passing env.current_contract_address() as admin.
- [ ] On cross-contract failure, execute_proposal emits emit_proposal_exec_failed and returns Err(GovernanceError::RegistryCallFailed) without marking proposal.status = Executed.
- [ ] Tests verify queued registry proposals mutate a real KeeperRegistry instance.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/events.rs`
- `contracts/governance/src/test.rs`
