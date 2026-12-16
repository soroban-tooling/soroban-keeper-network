---
title: "feat(rust-sdk): replace mock KeypairSigner with real Ed25519 Stellar signing and secret zeroization"
labels: [rust-sdk, security, enhancement, advanced]
epic: E29
wave: 8
depends_on: []
---

## Summary

KeypairSigner::sign_payload in rust-sdk/src/signing.rs currently echoes the input payload bytes as a mock stub instead of computing an Ed25519 signature. Replace it with real Ed25519 signing using ed25519-dalek and stellar-strkey, derive the G... public key from S... secret seeds, and zeroize secret key material on Drop.

## Acceptance criteria

- [ ] KeypairSigner::from_secret(seed_str) parses S... StrKey seeds, derives the G... Address, and rejects invalid seeds with SignerError::InvalidConfig.
- [ ] sign_payload computes a genuine 64-byte Ed25519 signature over the SHA-256 network-id-prefixed transaction payload.
- [ ] Secret seed/signing key bytes are wrapped with zeroize::ZeroizeOnDrop and Debug impl redacts private material.
- [ ] Unit tests verify signatures against ed25519-dalek verification and confirm invalid seeds error cleanly.

## Files

- `rust-sdk/src/signing.rs`
- `rust-sdk/Cargo.toml`
- `rust-sdk/src/lib.rs`
