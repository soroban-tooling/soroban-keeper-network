---
title: "fix(time-window): extend persistent storage TTLs on initialize and add renew_ttl"
labels: [contract, bug, correctness, good-first-issue]
epic: E25
wave: 6
depends_on: [0685]
---

## Summary

TimeWindowCondition::initialize in contracts/conditions/time-window/src/lib.rs stores DataKey::Start, DataKey::End, and DataKey::Initialized in Persistent storage, but only calls env.storage().instance().extend_ttl(...). Persistent entries can archive before a future time window opens, silently forcing is_met to return false.

## Acceptance criteria

- [ ] TimeWindowCondition::initialize calls extend_ttl on DataKey::Start, DataKey::End, and DataKey::Initialized in Persistent storage (covering at least CONDITION_BUMP_LEDGERS or window duration).
- [ ] A permissionless renew_ttl(env) entry point extends instance and persistent TTLs for active windows.
- [ ] contracts/conditions/time-window/src/test.rs advances ledgers across TTL thresholds and verifies entries remain unarchived.

## Files

- `contracts/conditions/time-window/src/lib.rs`
- `contracts/conditions/time-window/src/test.rs`
