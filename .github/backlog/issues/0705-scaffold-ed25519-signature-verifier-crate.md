---
title: "feat(verifier): scaffold Ed25519 signature reference verifier crate"
labels: [contract, enhancement, good-first-issue]
epic: E25
wave: 6
depends_on: []
---

## Summary

Create the contracts/verifiers/signature crate implementing the IKeeperVerifier trait from contracts/keeper-registry/src/verifier.rs. Right now contracts/verifiers/ only contains task-bound and test-support, leaving the signature verifier referenced in docs/VERIFIERS.md unbuilt.

## Acceptance criteria

- [ ] Create contracts/verifiers/signature/Cargo.toml targeting soroban-sdk with cdylib and rlib crate types
- [ ] Define SignatureVerifier contract struct in contracts/verifiers/signature/src/lib.rs exposing fn verify(env: Env, task_id: u64, keeper: Address, proof: Bytes) -> bool
- [ ] Verify cargo check -p keeper-signature-verifier succeeds cleanly for both host and wasm32-unknown-unknown targets

## Files

- `contracts/verifiers/signature/Cargo.toml`
- `contracts/verifiers/signature/src/lib.rs`
