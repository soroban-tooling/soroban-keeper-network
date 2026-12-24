---
title: "fix(price-threshold): migrate to oracle-client ReflectorPulseClient with staleness and decimal scaling"
labels: [contract, oracle, security, advanced]
epic: E25
wave: 6
depends_on: [0687, 0688]
---

## Summary

contracts/conditions/price-threshold/src/lib.rs queries a bespoke IOraclePrice::lastprice() -> (i128, u32) interface incompatible with ReflectorPulseClient in contracts/oracle-client/src/lib.rs, never verifies price timestamp staleness, and ignores decimals when comparing price > threshold.

## Acceptance criteria

- [ ] contracts/conditions/price-threshold/Cargo.toml depends on keeper-oracle-client (with testutils feature in dev-dependencies).
- [ ] PriceThresholdCondition stores oracle: Address, asset: oracle_client::Asset, threshold: u128 (normalized to 18 decimals), direction, and max_age_seconds (validated within 1..=86_400).
- [ ] is_met uses oracle_client::read_normalized(&env, &oracle, &asset, max_age_seconds) and returns false on stale, negative, missing, or panicking oracle responses.

## Files

- `contracts/conditions/price-threshold/Cargo.toml`
- `contracts/conditions/price-threshold/src/lib.rs`
- `contracts/conditions/price-threshold/src/test.rs`
