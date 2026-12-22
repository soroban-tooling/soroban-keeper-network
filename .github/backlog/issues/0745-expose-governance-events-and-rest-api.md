---
title: "feat(indexer): index all Governance events and expose proposal and voter REST endpoints"
labels: [indexer, enhancement, intermediate]
epic: E26
wave: 7
depends_on: [0744]
---

## Summary

Ensure indexer/src/ingest/parse.rs and governance.rs handle every event in contracts/governance/src/events.rs (proposed, vcast, passed, defeat, queued, executed, exfail, cancel, admig) and expose `/v1/governance/proposals`, `/v1/governance/proposals/{id}`, and `/v1/governance/voters/{address}` endpoints.

## Acceptance criteria

- [ ] Decode all governance topic pairs emitted by contracts/governance/src/events.rs including vote tallies and execution error codes
- [ ] Expose paginated proposal lifecycle and per-voter activity endpoints in indexer/src/api/rest.rs
- [ ] Integration tests verify full proposal lifecycle from Proposed -> VoteCast -> Passed -> Queued -> Executed

## Files

- `indexer/src/ingest/parse.rs`
- `indexer/src/ingest/governance.rs`
- `indexer/src/api/rest.rs`
- `indexer/src/api/types.rs`
