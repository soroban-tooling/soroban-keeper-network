---
title: "test(e2e): verify Rust SDK and skn CLI workflows against live testnet deployment"
labels: [rust-sdk, cli, testing, intermediate]
epic: E35
wave: 10
depends_on: [1027]
---

## Summary

Verify that rust-sdk clients (client.rs, governance_client.rs, treasury_client.rs) and the skn CLI (packages/cli) operate end-to-end against the post-audit Stellar Testnet deployment. Exercise task submission, status inspection, keeper reward withdrawal, and error decoding on live testnet transactions.

## Acceptance criteria

- [ ] skn CLI commands for config, task, keeper balance/withdraw, and admin views succeed against the live testnet profile
- [ ] rust-sdk integration tests and examples compile and decode v7 events and errors cleanly
- [ ] Any SDK or CLI discrepancies discovered against live v7 RPC responses are patched and re-tested

## Files

- `rust-sdk/src/client.rs`
- `rust-sdk/src/governance_client.rs`
- `rust-sdk/src/treasury_client.rs`
- `packages/cli/src/cli.ts`
