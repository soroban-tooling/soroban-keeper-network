---
title: "fix(rust-sdk): fix decode_event failing on 5-tuple TaskRegistered events"
labels: [rust-sdk, bug, correctness, intermediate]
epic: E29
wave: 8
depends_on: []
---

## Summary

decode_event in rust-sdk/src/events.rs unpacks ('reg', 'task') payloads as a 4-tuple (task_id, owner, reward, deadline), which fails with EventDecodeError::MalformedPayload on v6/v7 contracts emitting the 5-tuple (task_id, owner, reward, deadline, condition: Option<Address>). Add optional condition to TaskRegisteredEvent and decode 5-tuple (with 4-tuple fallback) cleanly.

## Acceptance criteria

- [ ] TaskRegisteredEvent in rust-sdk/src/events.rs includes pub condition: Option<Address>.
- [ ] decode_event successfully decodes both 5-tuple v6/v7 events (with Some(addr) and None) and legacy 4-tuple TaskRegistered events.
- [ ] Tests in rust-sdk/tests/client_tests.rs verify decoding of real contract-emitted TaskRegistered events.

## Files

- `rust-sdk/src/events.rs`
- `rust-sdk/tests/client_tests.rs`
