---
title: "feat(verifier): implement threshold multisig attestation verifier contract"
labels: [contract, security, enhancement, advanced]
epic: E25
wave: 6
depends_on: [0706]
---

## Summary

Implement an M-of-N threshold multisig attestation verifier in contracts/verifiers/multisig/src/lib.rs so high-value keeper tasks can require independent attestations from multiple off-chain watchers. Verify distinct signers from the configured attester set over a domain-separated payload including (network_id, registry, task_id, keeper, nonce).

## Acceptance criteria

- [ ] Decode threshold signature list from proof and verify at least M valid signatures from distinct registered attesters
- [ ] Reject duplicate signer entries in the same proof and return false instead of panicking on malformed proof bytes
- [ ] Tests validate 2-of-3 quorum pass, 1-of-3 failure, and duplicate-signature rejection

## Files

- `contracts/verifiers/multisig/Cargo.toml`
- `contracts/verifiers/multisig/src/lib.rs`
- `contracts/verifiers/multisig/src/test.rs`
