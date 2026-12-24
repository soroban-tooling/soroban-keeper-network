---
title: "feat(rust-sdk): update liquidation-keeper example to use HttpRpcTransport and KeypairSigner"
labels: [rust-sdk, keeper-bot, enhancement, good-first-issue]
epic: E29
wave: 8
depends_on: [0850, 0852, 0854, 0865]
---

## Summary

rust-sdk/examples/liquidation-keeper/src/main.rs needs to demonstrate real network execution using the newly implemented HttpRpcTransport, HttpEventTransport, RegistryEventStream, and real Ed25519 KeypairSigner. Update the example binary and README so operators have a working Rust reference keeper.

## Acceptance criteria

- [ ] examples/liquidation-keeper compiles and connects using HttpRpcTransport, HttpEventTransport, and KeypairSigner::from_secret.
- [ ] Loop streams TaskRegistered events, checks task condition/profitability, claims and executes tasks, and handles withdraw_rewards.
- [ ] examples/liquidation-keeper/README.md documents required env vars and how to run against testnet or Quickstart.

## Files

- `rust-sdk/examples/liquidation-keeper/src/main.rs`
- `rust-sdk/examples/liquidation-keeper/Cargo.toml`
- `rust-sdk/examples/liquidation-keeper/README.md`
