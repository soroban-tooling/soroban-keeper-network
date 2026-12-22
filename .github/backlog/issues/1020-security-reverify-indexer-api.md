---
title: "security(indexer): re-verify indexer rate-limiting, pagination, and WebSocket bounds"
labels: [security, indexer, testing, intermediate]
epic: E34
wave: 9
depends_on: []
---

## Summary

docs/INDEXER_SECURITY_REVIEW.md closed source-level findings IDX-SEC-01 through IDX-SEC-03 but noted that general availability still requires release-gate verification of proxy header trust, API-key isolation, and WebSocket resource caps. Re-verify all routes under indexer/src/api/ and update the security review sign-off.

## Acceptance criteria

- [ ] Integration tests confirm unverified API keys return 401 before rate-limit bucket allocation
- [ ] WebSocket stress tests confirm global 256-socket and per-identity 8-socket permit caps release cleanly on disconnect
- [ ] docs/INDEXER_SECURITY_REVIEW.md records the verified release commit and deployment proxy requirements

## Files

- `docs/INDEXER_SECURITY_REVIEW.md`
- `indexer/src/api/mod.rs`
- `indexer/tests/websocket_fanout.rs`
- `indexer/tests/queries.rs`
