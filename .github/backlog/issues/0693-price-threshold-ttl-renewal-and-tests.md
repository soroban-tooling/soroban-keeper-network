---
title: "fix(price-threshold): extend instance and persistent TTLs on configuration writes"
labels: [contract, correctness, testing, good-first-issue]
epic: E25
wave: 6
depends_on: [0689]
---

## Summary

Ensure PriceThresholdCondition uses consistent CONDITION_BUMP_THRESHOLD and CONDITION_BUMP_LEDGERS constants across instance and persistent storage keys, and add a permissionless renew_ttl entry point plus archival tests in contracts/conditions/price-threshold/src/test.rs.

## Acceptance criteria

- [ ] PriceThresholdCondition extends instance TTL on initialize and provides a permissionless renew_ttl helper.
- [ ] Constants match keeper-registry TTL policy (threshold 50_000, bump 100_000 ledgers).
- [ ] Tests in contracts/conditions/price-threshold/src/test.rs verify TTL extension past initial window.

## Files

- `contracts/conditions/price-threshold/src/lib.rs`
- `contracts/conditions/price-threshold/src/test.rs`
