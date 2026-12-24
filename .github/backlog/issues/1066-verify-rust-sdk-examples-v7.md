---
title: "feat(examples): verify rust-sdk examples against v7 registry, treasury, and governance"
labels: [rust-sdk, testing, docs, intermediate]
epic: E36
wave: 10
depends_on: [1052]
---

## Summary

rust-sdk/examples/calling-contract and rust-sdk/examples/liquidation-keeper demonstrate Rust cross-contract and off-chain keeper integration. Verify SUPPORTED_CONTRACT_VERSIONS includes v7, update example invocations if needed, and confirm all rust-sdk integration tests pass.

## Acceptance criteria

- [ ] rust-sdk/src/lib.rs SUPPORTED_CONTRACT_VERSIONS includes VERSION 7
- [ ] rust-sdk/examples/calling-contract and liquidation-keeper build and pass tests cleanly
- [ ] All tests in rust-sdk/tests/ pass under cargo test -p soroban-keeper-sdk

## Files

- `rust-sdk/src/lib.rs`
- `rust-sdk/examples/calling-contract/`
- `rust-sdk/examples/liquidation-keeper/`
- `rust-sdk/tests/integration_quickstart.rs`
