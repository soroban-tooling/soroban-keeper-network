---
title: "feat(rust-sdk): implement XDR transaction envelope assembly and footprint restoration in HttpRpcTransport"
labels: [rust-sdk, enhancement, correctness, advanced]
epic: E29
wave: 8
depends_on: [0850]
---

## Summary

HttpRpcTransport must construct valid Stellar Soroban TransactionEnvelope XDR payloads from InvocationRequest and assemble simulation results (SorobanTransactionData footprint, resource fees, auth entries, and signed DecoratedSignature attachments). Support automatic RestoreFootprint pre-transactions when simulation returns a restorePreamble for archived ledger entries.

## Acceptance criteria

- [ ] Transaction builder constructs TransactionV1Envelope with InvokeHostFunctionOp, sequence + 1, base fee + simulation minResourceFee, and SorobanTransactionData.
- [ ] When simulateTransaction returns restorePreamble, transport exposes or executes automatic restoreFootprint before retrying simulation (opt-in or configurable).
- [ ] SignedTransaction attaches the Ed25519 signature hint (last 4 bytes of public key) and 64-byte signature as DecoratedSignature into TransactionEnvelope.
- [ ] XDR round-trip unit tests verify envelope serialization, network ID hashing, and fee/footprint assembly.

## Files

- `rust-sdk/src/client.rs`
- `rust-sdk/src/signing.rs`
- `rust-sdk/Cargo.toml`
