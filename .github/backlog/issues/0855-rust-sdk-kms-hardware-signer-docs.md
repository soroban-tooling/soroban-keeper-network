---
title: "docs(rust-sdk): document TransactionSigner contract for KMS, HSM, and Ledger integrations"
labels: [rust-sdk, security, docs, good-first-issue]
epic: E29
wave: 8
depends_on: [0854]
---

## Summary

TransactionSigner in rust-sdk/src/signing.rs is intentionally abstract to support hardware wallets and cloud KMS, but lacks specification of the exact payload bytes passed to sign_payload and signature format expected back. Document the signing contract, error semantics, and an example remote KMS signer skeleton.

## Acceptance criteria

- [ ] Rustdoc on TransactionSigner specifies the input payload format (network-prefixed SHA-256 transaction hash vs raw envelope), 64-byte raw Ed25519 output expectation, and thread-safety guarantees.
- [ ] rust-sdk/README.md includes a clear example implementing TransactionSigner for a custom/KMS backend.
- [ ] cargo doc --no-deps builds without missing_docs warnings.

## Files

- `rust-sdk/src/signing.rs`
- `rust-sdk/README.md`
