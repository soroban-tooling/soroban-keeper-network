---
title: "feat(rust-sdk): implement HttpEventTransport for Soroban RPC getEvents"
labels: [rust-sdk, enhancement, intermediate]
epic: E29
wave: 8
depends_on: [0850]
---

## Summary

rust-sdk/src/stream.rs defines EventTransport for RegistryEventStream, but has no concrete HTTP implementation. Implement HttpEventTransport calling Soroban RPC's getEvents endpoint with contractId filters, startLedger/cursor pagination, and XDR topic/value decoding into EventPage.

## Acceptance criteria

- [ ] HttpEventTransport implements EventTransport::get_events against Soroban RPC getEvents.
- [ ] EventPage preserves RPC cursor for empty and non-empty pages and converts base64 topic/value XDR strings into ScVal.
- [ ] Transient HTTP/5xx failures return RpcCallError::Transport for RegistryEventStream retry handling.
- [ ] Mock HTTP tests verify multi-page cursor pagination and malformed-XDR error handling.

## Files

- `rust-sdk/src/stream.rs`
- `rust-sdk/src/lib.rs`
- `rust-sdk/Cargo.toml`
