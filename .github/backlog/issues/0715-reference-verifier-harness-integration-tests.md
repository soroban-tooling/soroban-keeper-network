---
title: "test(verifier): add end-to-end VerifierTestHarness integration suite for reference verifiers"
labels: [contract, testing, intermediate]
epic: E25
wave: 6
depends_on: [0707, 0710, 0711, 0712]
---

## Summary

Exercise every new reference verifier end to end against a real KeeperRegistry instance using VerifierTestHarness in contracts/verifiers/test-support/src/lib.rs. Confirm successful execute_task reward crediting as well as VerificationFailed isolation when proofs fail.

## Acceptance criteria

- [ ] Each reference verifier crate includes integration tests wired through keeper-registry-test-support VerifierTestHarness
- [ ] Verify failed verification emits TaskVerificationFailed, returns KeeperError::VerificationFailed, and leaves task claim lock intact
- [ ] Verify valid proofs transition tasks to Executed and credit keeper rewards accurately

## Files

- `contracts/verifiers/test-support/src/lib.rs`
- `contracts/verifiers/signature/src/test.rs`
- `contracts/verifiers/oracle/src/test.rs`
- `contracts/verifiers/target-state/src/test.rs`
- `contracts/verifiers/multisig/src/test.rs`
