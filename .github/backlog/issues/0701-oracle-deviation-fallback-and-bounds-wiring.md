---
title: "feat(oracle-deviation): wire fallback oracle and circuit-breaker bounds into OracleDeviationCondition"
labels: [contract, oracle, enhancement, intermediate]
epic: E25
wave: 6
depends_on: [0692, 0699]
---

## Summary

Integrate oracle-client's read_normalized_with_fallback and price bounds into OracleDeviationCondition in contracts/conditions/oracle-deviation/src/lib.rs so tasks using deviation triggers remain resilient during single-oracle outages or flash-spike anomalies.

## Acceptance criteria

- [ ] DeviationConfig supports optional fallback_oracle: Option<Address> while remaining backward-compatible for single-oracle initialization.
- [ ] is_met uses read_normalized_with_fallback when fallback_oracle is Some and checks non-zero reference/current price sanity.
- [ ] contracts/conditions/oracle-deviation/src/test.rs verifies failover when primary Reflector oracle is stale or reverts.

## Files

- `contracts/conditions/oracle-deviation/src/lib.rs`
- `contracts/conditions/oracle-deviation/src/test.rs`
