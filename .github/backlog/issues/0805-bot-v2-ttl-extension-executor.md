---
title: "feat(keeper-bot-v2): implement real Soroban TTL extension executor"
labels: [keeper-bot, enhancement, correctness, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

TtlExtensionExecutor in examples/keeper-bot-v2/src/index.ts currently returns a hardcoded stub proof ('ttl_extended') without submitting any Soroban footprint restoration or TTL extension transaction. Implement a real executor that decodes the target contract ID, ledger keys, and extend-to ledger from task calldata, builds and submits an Operation.extendFootprintTtl (or restoreFootprint when archived) transaction via rpc.Server, and returns the resulting transaction hash as proof bytes.

## Acceptance criteria

- [ ] TtlExtensionExecutor parses target contract address, storage key, and extendTo ledger count from task calldata and rejects malformed payloads without submitting.
- [ ] Executor simulates and submits Operation.extendFootprintTtl (falling back to Operation.restoreFootprint when simulation indicates archived entries) using the assigned SigningAccount.
- [ ] Returned TaskExecutionResult includes the confirmed transaction hash bytes as proof and actual fee paid in estimatedCostStroops.
- [ ] Unit tests with mocked rpc.Server verify valid TTL extension, archived-entry restoration, and malformed-calldata failure handling.

## Files

- `examples/keeper-bot-v2/src/index.ts`
- `examples/keeper-bot-v2/src/executors/interface.ts`
- `examples/keeper-bot-v2/src/executors/registry.ts`
