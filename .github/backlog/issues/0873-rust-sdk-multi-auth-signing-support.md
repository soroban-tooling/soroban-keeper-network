---
title: "feat(rust-sdk): add Soroban multi-auth entry signing for transfer_admin and accept_admin"
labels: [rust-sdk, security, enhancement, advanced]
epic: E29
wave: 8
depends_on: [0851, 0854]
---

## Summary

transfer_admin on KeeperRegistry and Treasury (as well as accept_admin on Governance) require two require_auth signatures inside SorobanAuthorizationEntry items, not just an envelope source signature. Add multi-auth entry signing helpers in rust-sdk/src/signing.rs and write_multi_auth plumbing in KeeperRegistryClient and HttpRpcTransport.

## Acceptance criteria

- [ ] AuthEntrySigner (or sign_auth_entries) signs non-invoker SorobanAuthorizationEntry items with network ID, contract auth preimage, and signatureExpirationLedger.
- [ ] KeeperRegistryClient::transfer_admin and TreasuryRpcClient::transfer_admin accept an additional incoming-admin auth signer and rebuild the envelope with signed auth entries.
- [ ] Unit tests verify dual-signature authorization entry construction matches Soroban host expectations.

## Files

- `rust-sdk/src/signing.rs`
- `rust-sdk/src/client.rs`
- `rust-sdk/src/treasury_client.rs`
