---
title: "feat(indexer): parse, persist, and expose verifier lifecycle events verfail, vattach, and vupdate"
labels: [indexer, enhancement, correctness, intermediate]
epic: E26
wave: 7
depends_on: [0734]
---

## Summary

Add TaskVerificationFailed (verfail, task), VerifierAttached (vattach, task), and VerifierUpdated (vupdate, task) from contracts/keeper-registry/src/events.rs into indexer/src/events.rs, ingest/parse.rs, and state.rs. Currently these events are counted as unrecognised and skipped during ingestion.

## Acceptance criteria

- [ ] Add EventType and EventPayload variants for verfail, vattach, and vupdate matching exact contract payload tuples
- [ ] Decode optional verifier addresses via optional_address_at in parse_event and update TaskState::verifier fold in state.rs
- [ ] Add round-trip parser and state-fold tests verifying TaskDetail reflects updated verifier addresses

## Files

- `indexer/src/events.rs`
- `indexer/src/ingest/parse.rs`
- `indexer/src/state.rs`
