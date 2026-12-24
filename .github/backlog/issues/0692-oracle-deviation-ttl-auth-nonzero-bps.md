---
title: "fix(oracle-deviation): extend instance TTL, add initializer auth, and reject zero basis_points"
labels: [contract, bug, security, intermediate]
epic: E25
wave: 6
depends_on: []
---

## Summary

OracleDeviationCondition::initialize in contracts/conditions/oracle-deviation/src/lib.rs never extends instance storage TTL, allows basis_points == 0 (which makes moved >= 0 trivially true for any price, bypassing the condition completely), and requires no caller authorization.

## Acceptance criteria

- [ ] initialize rejects basis_points == 0 (requiring 1..=BPS_SCALE) with DeviationError::InvalidBasisPoints.
- [ ] initialize requires admin/initializer auth and extends instance TTL (plus provides a permissionless renew_ttl entry point).
- [ ] contracts/conditions/oracle-deviation/src/test.rs tests basis_points == 0 rejection, auth requirement, and TTL survival.

## Files

- `contracts/conditions/oracle-deviation/src/lib.rs`
- `contracts/conditions/oracle-deviation/src/test.rs`
