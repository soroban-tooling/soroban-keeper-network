---
title: "feat(verifier): implement domain-separated Ed25519 signature verification"
labels: [contract, security, correctness, advanced]
epic: E25
wave: 6
depends_on: [0705]
---

## Summary

Implement cryptographic proof verification in SignatureVerifier::verify using env.crypto().ed25519_verify over a domain-separated payload binding (network_id, registry, task_id, keeper, nonce). Malformed or short proof byte slices must return false rather than panicking so KeeperRegistry::execute_task behaves cleanly.

## Acceptance criteria

- [ ] Hash canonical domain-separated tuple (env.ledger().network_id(), registry_address, task_id, keeper, nonce) before verifying the 64-byte Ed25519 signature
- [ ] Return false without panicking when proof length, nonce encoding, or signature bytes are malformed or invalid
- [ ] Unit tests verify valid proofs return true and altered task_id, keeper, network, or signature bytes return false

## Files

- `contracts/verifiers/signature/src/lib.rs`
- `contracts/verifiers/signature/src/test.rs`
