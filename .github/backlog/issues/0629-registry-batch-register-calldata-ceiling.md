---
title: "fix(keeper-registry): bound aggregate batch calldata bytes in batch_register_tasks"
labels: [contract, performance, security, intermediate]
epic: E23
wave: 6
depends_on: []
---

## Summary

batch_register_tasks in contracts/keeper-registry/src/batch.rs caps entry count at MAX_BATCH_SIZE and per-task calldata at MAX_CALLDATA_LEN, allowing up to 50 KiB of calldata plus 50 cross-contract token transfers in a single transaction, which can exceed Soroban per-tx write-bytes and CPU budgets. Add an explicit MAX_BATCH_CALLDATA_BYTES ceiling and empirically benchmark batch capacity in test/perf.rs.

## Acceptance criteria

- [ ] contracts/keeper-registry/src/constants.rs defines MAX_BATCH_CALLDATA_BYTES sized safely within Soroban transaction write-byte limits.
- [ ] batch_register_tasks sums params.calldata.len() upfront and returns KeeperError::CalldataTooLarge before any token transfer if the aggregate exceeds MAX_BATCH_CALLDATA_BYTES.
- [ ] contracts/keeper-registry/src/test/batch.rs and test/perf.rs test the aggregate calldata bound and log worst-case batch CPU and memory usage.

## Files

- `contracts/keeper-registry/src/batch.rs`
- `contracts/keeper-registry/src/constants.rs`
- `contracts/keeper-registry/src/test/batch.rs`
- `contracts/keeper-registry/src/test/perf.rs`
