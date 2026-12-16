---
title: "feat(verifier): add staleness bounds and oracle allowlist to oracle verifier"
labels: [contract, oracle, security, intermediate]
epic: E25
wave: 6
depends_on: [0709]
---

## Summary

Harden the oracle reference verifier against stale feeds and untrusted oracle addresses by enforcing an admin-configured max staleness age and approved oracle allowlist. Include admin rotation and instance TTL extension so long-lived tasks do not lose verifier config.

## Acceptance criteria

- [ ] Reject proofs referencing unapproved oracle addresses or price timestamps older than max_staleness_secs relative to env.ledger().timestamp()
- [ ] Expose initialize, set_max_staleness, set_oracle_allowed, and transfer_admin guarded by require_auth
- [ ] Unit tests cover stale timestamps, future timestamp overflow safety, and non-allowlisted oracle rejection

## Files

- `contracts/verifiers/oracle/src/lib.rs`
- `contracts/verifiers/oracle/src/test.rs`
