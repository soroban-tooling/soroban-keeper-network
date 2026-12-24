---
title: "feat(ops): expose /healthz and /readyz probes on canary and contract-monitor HTTP servers"
labels: [observability, enhancement, good-first-issue]
epic: E32
wave: 9
depends_on: [0946]
---

## Summary

startMonitorServer in ops/src/contract-monitor.mjs only responds to /metrics and / while returning 404 for health probes, preventing Docker Compose or Kubernetes from verifying whether polling has stalled. Add /healthz (always 200 while server is up) and /readyz (503 until the first sample completes or if last successful poll exceeds 2 * intervalMs). Keep /healthz and /readyz unauthenticated or separately configurable for orchestrator probes.

## Acceptance criteria

- [ ] GET /healthz returns 200 JSON status while the HTTP server is running.
- [ ] GET /readyz returns 503 before the first poll/round completes or when stale beyond 2 * intervalMs, and 200 when healthy.
- [ ] ops/test/contract-monitor.test.mjs asserts readiness transitions and stale-poll 503 behavior.

## Files

- `ops/src/contract-monitor.mjs`
- `ops/canary/index.mjs`
- `ops/contract-monitor/index.mjs`
- `ops/test/contract-monitor.test.mjs`
