---
title: "feat(rust-sdk): add typed decode_treasury_error and missing KeeperClient methods"
labels: [rust-sdk, enhancement, correctness, intermediate]
epic: E29
wave: 8
depends_on: [0863]
---

## Summary

rust-sdk/src/treasury_client.rs lacks a typed error decoder equivalent to decode_governance_error, and in-process KeeperClient in rust-sdk/src/client.rs is missing set_reputation_floor, reputation_floor, update_verifier, max_pending_credits, max_batch_size, transfer_admin, and upgrade. Add typed TreasuryError decoding and bring KeeperClient into parity with KeeperRegistryClient.

## Acceptance criteria

- [ ] decode_treasury_error decodes all TreasuryError variants by contract error discriminant.
- [ ] KeeperClient exposes set_reputation_floor, reputation_floor, update_verifier, max_pending_credits, max_batch_size, transfer_admin, and upgrade.
- [ ] Tests in client_tests.rs and treasury_client_tests.rs cover all newly added methods and error codes.

## Files

- `rust-sdk/src/treasury_client.rs`
- `rust-sdk/src/client.rs`
- `rust-sdk/src/lib.rs`
- `rust-sdk/tests/treasury_client_tests.rs`
