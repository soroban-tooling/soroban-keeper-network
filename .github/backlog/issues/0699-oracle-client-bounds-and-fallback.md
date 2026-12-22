---
title: "feat(oracle-client): add circuit-breaker price bounds and fallback oracle adapter"
labels: [contract, oracle, security, advanced]
epic: E25
wave: 6
depends_on: []
---

## Summary

contracts/oracle-client/src/lib.rs provides read_normalized against a single Reflector oracle with no outlier circuit breaker or backup oracle fallback. If a primary Reflector instance stalls, exceeds max_age_seconds, or reports an anomalous zero/extreme spike, downstream conditions fail closed permanently until manual intervention. Add bounded and fallback helpers to oracle-client.

## Acceptance criteria

- [ ] read_normalized_bounded checks min_price <= price <= max_price (in 18-decimal normalized units), returning None if violated.
- [ ] read_normalized_with_fallback queries primary oracle first and transparently falls back to secondary oracle (e.g., alternate Reflector feed) if primary errors, is stale, or returns None.
- [ ] Unit tests in contracts/oracle-client/src/lib.rs cover primary healthy, primary stale -> fallback, primary panic -> fallback, and out-of-bounds circuit breaker.

## Files

- `contracts/oracle-client/src/lib.rs`
- `contracts/oracle-client/src/mock.rs`
