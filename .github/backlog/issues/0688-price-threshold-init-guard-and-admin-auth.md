---
title: "fix(price-threshold): add AlreadyInitialized guard and admin auth to initialize"
labels: [contract, bug, security, intermediate]
epic: E25
wave: 6
depends_on: [0686]
---

## Summary

PriceThresholdCondition::initialize in contracts/conditions/price-threshold/src/lib.rs has no initialization guard and no require_auth(), allowing any external attacker to overwrite the oracle address, threshold, and direction on a deployed condition contract and hijack task claimability.

## Acceptance criteria

- [ ] ConditionError adds AlreadyInitialized and Unauthorized (or InvalidConfig) variants.
- [ ] initialize checks DataKey::Initialized (returning Err(ConditionError::AlreadyInitialized) on repeat calls) and authenticates the initializer or stored admin.
- [ ] Tests confirm a second initialize call fails with AlreadyInitialized and leaves stored configuration intact.

## Files

- `contracts/conditions/price-threshold/src/lib.rs`
- `contracts/conditions/price-threshold/src/test.rs`
