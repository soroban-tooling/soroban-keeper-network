---
title: "test(rust-sdk): expand Quickstart integration test to exercise HttpRpcTransport, KeypairSigner, and v7 flows"
labels: [rust-sdk, testing, advanced]
epic: E29
wave: 8
depends_on: [0851, 0852, 0854, 0867, 0868, 0871]
---

## Summary

rust-sdk/tests/integration_quickstart.rs currently uses a Stellar CLI shelling transport stub rather than testing the SDK's own HTTP transport and signer. Update the Quickstart integration suite to test HttpRpcTransport, HttpEventTransport, Ed25519 KeypairSigner, v7 task registration with conditions, staking/withdrawal, and Treasury/Governance RPC clients end-to-end.

## Acceptance criteria

- [ ] integration_quickstart.rs runs end-to-end against a live Stellar Quickstart node using HttpRpcTransport and KeypairSigner without shelling out for transaction submission.
- [ ] Suite verifies task registration (with condition), RegistryEventStream decoding, claim/execute/withdraw, reputation read, and treasury/governance calls.
- [ ] Test remains opt-in via QUICKSTART_RPC_URL env guard so standard cargo test runs stay fast and offline.

## Files

- `rust-sdk/tests/integration_quickstart.rs`
- `rust-sdk/tests/registry_client_tests.rs`
