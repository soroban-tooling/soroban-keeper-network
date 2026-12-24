---
title: "feat(verifier): support attester set rotation and threshold updates in multisig verifier"
labels: [contract, security, intermediate]
epic: E25
wave: 6
depends_on: [0712]
---

## Summary

Add admin lifecycle management to MultisigVerifier so operators can rotate attester public keys, update the M-of-N threshold, and rotate the admin address while preserving persistent nonce replay protection and storage TTLs.

## Acceptance criteria

- [ ] Validate 1 <= threshold <= attesters.len() on initialize and update_attesters calls
- [ ] Bump instance and persistent storage TTLs on configuration updates and consumed nonce writes
- [ ] Tests confirm invalid thresholds fail and rotated attester keys take effect immediately without breaking replay protection

## Files

- `contracts/verifiers/multisig/src/lib.rs`
- `contracts/verifiers/multisig/src/test.rs`
