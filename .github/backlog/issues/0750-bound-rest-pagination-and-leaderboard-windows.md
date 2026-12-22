---
title: "security(indexer): enforce strict pagination caps and window bounds across all REST endpoints"
labels: [indexer, security, correctness, intermediate]
epic: E26
wave: 7
depends_on: [0741, 0743, 0745]
---

## Summary

Enforce IDX-SEC-02 work bounds uniformly across both existing and newly added REST endpoints in indexer/src/api/rest.rs and queries/leaderboard.rs. Validate that extreme limit values, negative or unaligned leaderboard timestamps, and unbounded feed scans are clamped or rejected with 400.

## Acceptance criteria

- [ ] Clamp or validate pagination limits on all task, feed, slash, dispute, treasury, and governance endpoints
- [ ] Reject invalid leaderboard time ranges (since > until or negative timestamps) with typed 400 Bad Request and keep minute-aligned cache keys
- [ ] Add unit tests verifying no endpoint permits unbounded table scans or cache cardinality explosion

## Files

- `indexer/src/api/rest.rs`
- `indexer/src/queries/leaderboard.rs`
