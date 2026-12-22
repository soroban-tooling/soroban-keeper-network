---
title: "fix(governance): verify authorized admin and stored registry in accept_admin"
labels: [contract, bug, security, intermediate]
epic: E24
wave: 6
depends_on: [0649]
---

## Summary

GovernanceContract::accept_admin in contracts/governance/src/lib.rs accepts arbitrary current_admin and registry parameters without checking them against DataKey::Admin or DataKey::Registry. Any caller could invoke accept_admin pointing to an arbitrary contract, confusing off-chain listeners or abusing governance's auth context.

## Acceptance criteria

- [ ] accept_admin verifies registry == stored DataKey::Registry (returning InvalidParameterValue or Unauthorized otherwise) and checks current_admin against stored DataKey::Admin (or requires stored admin auth).
- [ ] accept_admin emits emit_admin_migrated on success.
- [ ] Tests in contracts/governance/src/test.rs verify mismatched registry or unauthorized caller is rejected.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/events.rs`
- `contracts/governance/src/test.rs`
