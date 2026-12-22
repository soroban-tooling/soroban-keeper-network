---
title: "fix(rust-sdk): replace blocking std::thread::sleep in RpcTransport and EventTransport with tokio::time::sleep"
labels: [rust-sdk, bug, performance, intermediate]
epic: E29
wave: 8
depends_on: [0850, 0852]
---

## Summary

RpcTransport::sleep in rust-sdk/src/client.rs and EventTransport::sleep in rust-sdk/src/stream.rs default to std::thread::sleep inside async methods, which stalls Tokio worker threads during retry backoff and stream polling. Replace the blocking sleep in HTTP transports (and feature-gated tokio runtime support) with non-blocking tokio::time::sleep.

## Acceptance criteria

- [ ] HttpRpcTransport and HttpEventTransport override sleep() using tokio::time::sleep without blocking async executor threads.
- [ ] Default trait methods avoid std::thread::sleep when the async/tokio feature is active.
- [ ] Async unit tests verify concurrent tasks continue making progress while backoff sleep is awaited.

## Files

- `rust-sdk/src/client.rs`
- `rust-sdk/src/stream.rs`
- `rust-sdk/Cargo.toml`
