---
title: "security(ops): bind monitor HTTP servers to 127.0.0.1 with optional bearer token auth"
labels: [observability, security, enhancement, intermediate]
epic: E32
wave: 9
depends_on: []
---

## Summary

startMonitorServer in ops/src/contract-monitor.mjs calls server.listen(port) with no host argument, binding on all interfaces (0.0.0.0 / ::) without authentication, exposing operational metrics on public hosts. Bind to 127.0.0.1 by default (overridable via METRICS_HOST for Docker networking) and support constant-time Bearer token validation when METRICS_AUTH_TOKEN is configured. Update Prometheus scrape config comments accordingly.

## Acceptance criteria

- [ ] startMonitorServer binds to 127.0.0.1 by default unless an explicit host option or METRICS_HOST is provided.
- [ ] When authToken / METRICS_AUTH_TOKEN is configured, requests without a matching Bearer token receive HTTP 401.
- [ ] Unit tests in ops/test/ verify localhost binding, 401 rejection on bad tokens, and 200 metric response on valid tokens.

## Files

- `ops/src/contract-monitor.mjs`
- `ops/canary/index.mjs`
- `ops/contract-monitor/index.mjs`
- `ops/test/contract-monitor.test.mjs`
