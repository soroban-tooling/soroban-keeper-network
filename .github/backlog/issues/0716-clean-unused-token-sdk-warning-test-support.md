---
title: "chore(verifier): remove unused soroban-token-sdk dependency from test-support"
labels: [contract, tooling, good-first-issue]
epic: E25
wave: 6
depends_on: []
---

## Summary

Remove the unused soroban-token-sdk dependency declared in contracts/verifiers/test-support/Cargo.toml that triggers unused dependency/crate warnings during workspace builds. Confirm VerifierTestHarness continues compiling and passing all tests cleanly without it.

## Acceptance criteria

- [ ] Remove soroban-token-sdk from contracts/verifiers/test-support/Cargo.toml
- [ ] Update Cargo.lock and verify cargo test -p keeper-registry-test-support and cargo clippy emit zero unused dependency warnings

## Files

- `contracts/verifiers/test-support/Cargo.toml`
- `Cargo.lock`
