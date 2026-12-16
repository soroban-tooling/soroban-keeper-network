---
title: "feat(verifier): emit structured diagnostic events on proof rejection in reference verifiers"
labels: [contract, observability, good-first-issue]
epic: E25
wave: 6
depends_on: [0707, 0710, 0712]
---

## Summary

Emit concise diagnostic reason events before returning false in reference verifiers as recommended in docs/VERIFIER_DESIGN.md section 1. Because IKeeperVerifier::verify returns a plain bool, verifier-level events allow off-chain keeper bots to distinguish expired nonces from stale oracle prices or insufficient quorum.

## Acceptance criteria

- [ ] Emit short symbol-tagged diagnostic events on proof rejection paths in signature, oracle, and multisig verifiers
- [ ] Verify diagnostic events do not leak sensitive state and still allow execute_task to isolate rejection as VerificationFailed

## Files

- `contracts/verifiers/signature/src/lib.rs`
- `contracts/verifiers/oracle/src/lib.rs`
- `contracts/verifiers/multisig/src/lib.rs`
