---
title: "feat(governance): support two-step accept_admin handoff for registry and treasury"
labels: [contract, enhancement, security, intermediate]
epic: E24
wave: 6
depends_on: [0622, 0623, 0650]
---

## Summary

GovernanceContract::accept_admin currently calls single-step transfer_admin(current_admin, governance). Update GovernanceContract to support calling accept_admin on KeeperRegistry and Treasury after the current admin invokes propose_admin(governance), plus an accept_treasury_admin entry point.

## Acceptance criteria

- [ ] GovernanceContract exposes accept_registry_admin and accept_treasury_admin calling accept_admin(env.current_contract_address()) on the stored Registry or Treasury.
- [ ] Both entry points check DataKey::Initialized and restrict invocation to stored governance admin.
- [ ] Tests verify full propose_admin -> GovernanceContract::accept_registry_admin and accept_treasury_admin handoffs.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/events.rs`
- `contracts/governance/src/test.rs`
