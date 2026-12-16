---
title: "feat(registry): implement advisory vetted verifier allowlist and query views"
labels: [contract, security, enhancement, intermediate]
epic: E25
wave: 6
depends_on: []
---

## Summary

Implement the optional admin-curated vetted verifier registry specified in docs/VERIFIER_DESIGN.md section 5 inside KeeperRegistry without restricting permissionless execution. Exposing add_vetted_verifier, remove_vetted_verifier, and is_vetted_verifier lets keeper bots and dashboards distinguish audited verifiers from arbitrary contracts.

## Acceptance criteria

- [ ] Add add_vetted_verifier(admin, verifier) and remove_vetted_verifier(admin, verifier) guarded by admin auth and emitting VerifierVetted/VerifierUnvetted events
- [ ] Add read-only is_vetted_verifier(verifier) -> bool view function with persistent/instance storage TTL management
- [ ] Tests verify non-admin calls fail with Unauthorized and execute_task continues working permissionlessly for unvetted verifiers

## Files

- `contracts/keeper-registry/src/lib.rs`
- `contracts/keeper-registry/src/storage.rs`
- `contracts/keeper-registry/src/events.rs`
- `contracts/keeper-registry/src/test/verifier.rs`
