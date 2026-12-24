---
title: "feat(indexer): support filtering and streaming staking, dispute, treasury, and governance events via WebSocket"
labels: [indexer, enhancement, intermediate]
epic: E26
wave: 7
depends_on: [0741, 0743, 0745]
---

## Summary

Extend WebSocket subscription filters and replay in indexer/src/api/websocket.rs so dashboards and keeper bots receive live staking, slashing, execution dispute, verifier, treasury, and governance events over /v1/stream, with optional contract_id filtering.

## Acceptance criteria

- [ ] Accept all new EventType names and optional contract_id filter in WebSocket SubscribeFilter validation
- [ ] Verify replay and live broadcast deliver matching multi-contract events in cursor order
- [ ] Add WebSocket fan-out tests covering staking, dispute, and governance event filters

## Files

- `indexer/src/api/websocket.rs`
- `indexer/tests/websocket_fanout.rs`
