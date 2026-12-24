---
title: "fix(oracle-client): harden read_normalized edge cases and MockReflectorOracle tests"
labels: [contract, oracle, testing, intermediate]
epic: E25
wave: 6
depends_on: []
---

## Summary

Audit contracts/oracle-client/src/lib.rs::read_normalized and contracts/oracle-client/src/mock.rs for edge cases including future-dated timestamps (data.timestamp > now), max_age_seconds == 0 exact-ledger matches, decimals > 18 rejection, and negative/zero prices, and ensure MockReflectorOracle supports simulating staleness and panics.

## Acceptance criteria

- [ ] read_normalized rejects data.price <= 0, decimals > 18, data.timestamp > now, and now - data.timestamp > max_age_seconds, and handles max_age_seconds == 0 cleanly when data.timestamp == now.
- [ ] contracts/oracle-client/src/mock.rs supports configuring per-asset timestamps, decimals, and simulated failure modes for downstream tests.
- [ ] Unit tests in contracts/oracle-client/src/lib.rs verify every edge case and 18-decimal normalization precision.

## Files

- `contracts/oracle-client/src/lib.rs`
- `contracts/oracle-client/src/mock.rs`
