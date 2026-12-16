---
title: "feat(treasury): add two-step propose_admin and accept_admin transfer"
labels: [contract, security, enhancement, intermediate]
epic: E23
wave: 6
depends_on: [0622]
---

## Summary

Mirror KeeperRegistry's two-step admin handoff in contracts/treasury/src/admin.rs so multisig operators and the GovernanceContract can safely take over Treasury administration across separate transactions without needing simultaneous dual-auth.

## Acceptance criteria

- [ ] Treasury implements propose_admin, accept_admin, cancel_admin_transfer, and pending_admin view using DataKey::PendingAdmin.
- [ ] TreasuryError::NoPendingAdmin is added in errors.rs and documented in docs/ERRORS.md.
- [ ] contracts/treasury/src/test/admin.rs tests propose, accept, unauthorized accept rejection, and cancel flows.

## Files

- `contracts/treasury/src/admin.rs`
- `contracts/treasury/src/types.rs`
- `contracts/treasury/src/events.rs`
- `contracts/treasury/src/views.rs`
- `contracts/treasury/src/errors.rs`
- `contracts/treasury/src/test/admin.rs`
- `docs/ERRORS.md`
