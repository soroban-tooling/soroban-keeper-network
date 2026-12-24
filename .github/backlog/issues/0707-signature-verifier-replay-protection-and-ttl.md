---
title: "feat(verifier): add nonce replay protection and storage TTL renewal to signature verifier"
labels: [contract, security, correctness, intermediate]
epic: E25
wave: 6
depends_on: [0706]
---

## Summary

Prevent proof replay across claims or resubmissions in SignatureVerifier by tracking consumed (task_id, keeper, nonce) keys in persistent storage. Extend both instance and persistent storage TTLs on state writes so verifier configuration and replay records do not expire before task execution.

## Acceptance criteria

- [ ] Store consumed nonces in persistent storage scoped by (task_id, keeper, nonce) and return false if a nonce was already used
- [ ] Extend instance storage TTL on admin/config writes and persistent TTL on nonce writes using bumped Soroban thresholds
- [ ] Tests confirm replaying an identical valid proof for the same task and keeper returns false on the second verify invocation

## Files

- `contracts/verifiers/signature/src/lib.rs`
- `contracts/verifiers/signature/src/test.rs`
