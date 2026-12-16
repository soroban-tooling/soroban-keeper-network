---
title: "feat(rust-sdk): bump SUPPORTED_CONTRACT_VERSIONS to 1..=7 and add compatibility check helper"
labels: [rust-sdk, enhancement, good-first-issue]
epic: E29
wave: 8
depends_on: []
---

## Summary

SUPPORTED_CONTRACT_VERSIONS in rust-sdk/src/lib.rs is currently 1..=6, lagging behind contracts/keeper-registry/src/constants.rs::VERSION = 7. Update SUPPORTED_CONTRACT_VERSIONS to 1..=7 and add version() and check_contract_compatibility() on KeeperRegistryClient.

## Acceptance criteria

- [ ] SUPPORTED_CONTRACT_VERSIONS in rust-sdk/src/lib.rs is 1..=7.
- [ ] KeeperRegistryClient::version() reads the on-chain version() u32 and check_contract_compatibility() reports compatible/older/newer status.
- [ ] VERSIONING.md and unit tests reflect v7 compatibility.

## Files

- `rust-sdk/src/lib.rs`
- `rust-sdk/src/client.rs`
- `rust-sdk/VERSIONING.md`
