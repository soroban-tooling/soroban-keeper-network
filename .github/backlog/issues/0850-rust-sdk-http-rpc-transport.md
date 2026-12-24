---
title: "feat(rust-sdk): implement HttpRpcTransport over Soroban JSON-RPC"
labels: [rust-sdk, enhancement, advanced]
epic: E29
wave: 8
depends_on: []
---

## Summary

rust-sdk/src/client.rs defines the RpcTransport trait but ships no real network implementation, blocking live testnet or mainnet usage. Implement HttpRpcTransport using reqwest and serde_json to perform getAccount, getLatestLedger, simulateTransaction, sendTransaction, and getTransaction confirmation polling against Soroban RPC endpoints.

## Acceptance criteria

- [ ] HttpRpcTransport implements RpcTransport::simulate and RpcTransport::submit against standard Soroban JSON-RPC v2 methods.
- [ ] HTTP transport errors, RPC JSON-RPC error objects, and FAILED transaction results map cleanly to RpcCallError::Transport or RpcCallError::Contract(code).
- [ ] Confirmation polling respects configurable confirmation timeout and poll interval without busy-waiting.
- [ ] Unit tests using a mock HTTP server (wiremock or local tokio listener) verify simulate, send, and confirmation polling.

## Files

- `rust-sdk/Cargo.toml`
- `rust-sdk/src/lib.rs`
- `rust-sdk/src/client.rs`
- `rust-sdk/src/retry.rs`
