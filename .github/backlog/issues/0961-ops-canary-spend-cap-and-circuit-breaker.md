---
title: "feat(ops): add mainnet canary safety guards for spend cap, circuit breaker, and key hygiene"
labels: [observability, security, enhancement, intermediate]
epic: E32
wave: 9
depends_on: [0942, 0943]
---

## Summary

Running an automated funded canary on mainnet without spend bounds risks draining the canary account during an RPC or bot outage loop. Add CANARY_MAX_REWARD_STROOPS validation, a circuit breaker pausing registrations after CANARY_MAX_CONSECUTIVE_FAILURES missed rounds (plus an exposed gauge), and secret redaction on error logs in ops/canary/index.mjs.

## Acceptance criteria

- [ ] createCanary refuses rewards exceeding CANARY_MAX_REWARD_STROOPS and opens its circuit breaker after configured consecutive failures.
- [ ] A canary circuit-breaker gauge is exported so operators are alerted when the canary halts automatically.
- [ ] ops/test/canary.test.mjs verifies circuit breaker tripping, metric reporting, and secret-free error formatting.

## Files

- `ops/src/canary.mjs`
- `ops/canary/index.mjs`
- `ops/src/metrics.mjs`
- `ops/test/canary.test.mjs`
