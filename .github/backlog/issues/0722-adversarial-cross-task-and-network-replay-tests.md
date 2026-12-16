---
title: "test(verifier): add adversarial cross-task, cross-keeper, and cross-network replay tests"
labels: [contract, security, testing, intermediate]
epic: E25
wave: 6
depends_on: [0707, 0712]
---

## Summary

Add focused adversarial test suites verifying that valid proofs from one task, keeper, registry address, or network passphrase cannot be replayed on another in SignatureVerifier and MultisigVerifier. Cover expired claim re-claims by a second keeper attempting to reuse the first keeper's proof.

## Acceptance criteria

- [ ] Test proof rejection when replayed across different task_id, keeper address, registry contract address, or ledger network_id
- [ ] Test front-running attempt where keeper B intercepts keeper A's emitted exec proof and submits it on a duplicate task
- [ ] All adversarial tests pass under cargo test --workspace

## Files

- `contracts/verifiers/signature/src/test.rs`
- `contracts/verifiers/multisig/src/test.rs`
