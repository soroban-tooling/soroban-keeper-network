---
title: "security(indexer): audit and harden IDX-SEC-01 auth-before-bucket enforcement and key header validation"
labels: [indexer, security, testing, intermediate]
epic: E26
wave: 7
depends_on: []
---

## Summary

Harden the IDX-SEC-01 authentication path in indexer/src/api/rate_limit.rs and auth.rs against malformed or oversized X-API-Key/Bearer headers and database lookup contention. Ensure rejected credentials never allocate rate-limit buckets and add regression tests for secret length bounds and revocation.

## Acceptance criteria

- [ ] Reject overly long or non-ASCII API key headers with 401 before hashing or querying SQLite
- [ ] Verify invalid, malformed, or revoked keys never insert entries into RateLimiter buckets
- [ ] Add dedicated security regression tests in indexer/src/api/rate_limit.rs covering IDX-SEC-01 edge cases

## Files

- `indexer/src/api/rate_limit.rs`
- `indexer/src/api/auth.rs`
