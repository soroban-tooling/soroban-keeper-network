---
title: "feat(rust-sdk): implement RPC-backed GovernanceRpcClient over RpcTransport"
labels: [rust-sdk, enhancement, intermediate]
epic: E29
wave: 8
depends_on: [0850, 0869, 0870]
---

## Summary

GovernanceClient in rust-sdk/src/governance_client.rs only operates over an in-process soroban_sdk::Env, leaving Rust applications with no network-capable governance client. Implement an async GovernanceRpcClient<T: RpcTransport> exposing proposal creation, voting, evaluation, queuing, execution, accept_admin, and all view functions.

## Acceptance criteria

- [ ] GovernanceRpcClient<T: RpcTransport> implements initialize, create_proposal, vote, evaluate_proposal, queue_proposal, execute_proposal, accept_admin, and all proposal/tally/config views.
- [ ] Errors map to typed GovernanceError variants via error-code decoding.
- [ ] Unit tests in rust-sdk/tests/governance_client_tests.rs verify full RPC proposal lifecycle against mock RpcTransport.

## Files

- `rust-sdk/src/governance_client.rs`
- `rust-sdk/src/lib.rs`
- `rust-sdk/tests/governance_client_tests.rs`
