---
title: "feat(verifier): add admin key rotation and signer management to signature verifier"
labels: [contract, security, intermediate]
epic: E25
wave: 6
depends_on: [0706]
---

## Summary

Add initialize, set_signer, and transfer_admin entry points to SignatureVerifier so operators can rotate compromised Ed25519 attestor public keys and transfer contract administration without redeploying tasks. All mutating methods must enforce require_auth on the current admin and reject double initialization.

## Acceptance criteria

- [ ] Implement initialize(admin, registry, signer_pubkey) rejecting repeated initialization with a typed error
- [ ] Implement set_signer(admin, new_pubkey) and transfer_admin(admin, new_admin) requiring current admin authorization and emitting rotation events
- [ ] Tests verify unauthorized callers fail auth checks and newly rotated signers immediately validate subsequent proofs

## Files

- `contracts/verifiers/signature/src/lib.rs`
- `contracts/verifiers/signature/src/test.rs`
