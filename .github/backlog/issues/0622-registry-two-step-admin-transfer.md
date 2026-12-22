---
title: "feat(keeper-registry): add two-step propose_admin and accept_admin transfer"
labels: [contract, security, enhancement, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

KeeperRegistry::transfer_admin in contracts/keeper-registry/src/admin.rs requires simultaneous signatures from both admin and new_admin in one transaction, which is brittle for multi-sig wallets and DAO governance migrations. Add DataKey::PendingAdmin, propose_admin, accept_admin, cancel_admin_transfer, and a pending_admin view while keeping transfer_admin for backward compatibility.

## Acceptance criteria

- [ ] propose_admin(admin, pending_admin) authenticates current admin, sets DataKey::PendingAdmin, bumps instance TTL, and emits an event.
- [ ] accept_admin(pending_admin) verifies pending_admin matches DataKey::PendingAdmin, calls pending_admin.require_auth(), updates DataKey::Admin, clears PendingAdmin, and emits emit_admin_transferred.
- [ ] cancel_admin_transfer(admin) clears DataKey::PendingAdmin, and tests in test/admin.rs cover full handoff, wrong-caller rejection, and cancellation.

## Files

- `contracts/keeper-registry/src/admin.rs`
- `contracts/keeper-registry/src/types.rs`
- `contracts/keeper-registry/src/events.rs`
- `contracts/keeper-registry/src/views.rs`
- `contracts/keeper-registry/src/test/admin.rs`
