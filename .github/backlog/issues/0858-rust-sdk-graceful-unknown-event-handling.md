---
title: "fix(rust-sdk): prevent unknown event topics from failing RegistryEventStream"
labels: [rust-sdk, bug, correctness, intermediate]
epic: E29
wave: 8
depends_on: []
---

## Summary

decode_event in rust-sdk/src/events.rs returns Err(EventDecodeError::UnknownTopic), causing RegistryEventStream::next in stream.rs to yield an EventStreamError::Decode whenever the contract emits a newer event type. Add an Unknown variant (or stream skip configuration) so forward-compatible consumers are not disrupted by unrecognized topics.

## Acceptance criteria

- [ ] KeeperEvent includes Unknown { first: Symbol, second: Symbol } (or decode_event_lossy / configurable skip mode on RegistryEventStream) so unknown contract topics do not abort stream loops.
- [ ] Malformed payloads for known topics still surface EventDecodeError::MalformedPayload.
- [ ] Stream tests in rust-sdk/src/stream.rs verify unknown topics advance the cursor cleanly.

## Files

- `rust-sdk/src/events.rs`
- `rust-sdk/src/stream.rs`
- `rust-sdk/src/lib.rs`
