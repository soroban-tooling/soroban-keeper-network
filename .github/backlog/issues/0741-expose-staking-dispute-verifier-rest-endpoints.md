---
title: "feat(indexer): expose REST endpoints for keeper stakes, slashes, disputes, and verifiers"
labels: [indexer, staking, enhancement, intermediate]
epic: E26
wave: 7
depends_on: [0740]
---

## Summary

Expose typed `/v1` REST endpoints in indexer/src/api/rest.rs and types.rs for querying keeper stake and unbond status, slash history and appeals, task disputes, and attached task verifiers. Extend TaskDetail and AdminConfigResponse so dashboards and bots have full v7 contract visibility.

## Acceptance criteria

- [ ] Add GET /v1/keepers/{keeper}/stake, GET /v1/slashes, and GET /v1/tasks/{task_id}/disputes routes with bounded cursor pagination
- [ ] Extend TaskDetail with verifier address and dispute status, and AdminConfigResponse with min_stake, dispute_window_ledgers, and reputation_floor_bps
- [ ] Add integration tests verifying HTTP 200 responses, address normalization, and 404/400 handling

## Files

- `indexer/src/api/rest.rs`
- `indexer/src/api/types.rs`
- `indexer/src/api/mod.rs`
- `indexer/tests/queries.rs`
