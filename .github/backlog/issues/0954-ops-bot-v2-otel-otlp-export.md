---
title: "feat(ops): add optional OpenTelemetry OTLP trace export to keeper-bot-v2"
labels: [observability, keeper-bot, enhancement, advanced]
epic: E32
wave: 9
depends_on: [0953]
---

## Summary

Complete deferred E18 OpenTelemetry trace export for examples/keeper-bot-v2 by adding optional @opentelemetry/sdk-node and OTLP HTTP/gRPC exporters gated on OTEL_EXPORTER_OTLP_ENDPOINT. Instrument candidate discovery, RPC simulation, claim_task, and execute_task phases with child spans linked to task IDs and ledger sequences. Ensure signing keys and secret-manager errors never enter span attributes.

## Acceptance criteria

- [ ] keeper-bot-v2 emits spans for each polling round and task execution lifecycle when OTEL_EXPORTER_OTLP_ENDPOINT is set.
- [ ] No secret keys, env credentials, or raw RPC auth headers appear in span attributes or resource metadata.
- [ ] Unit tests verify trace-context creation and zero-op fallback when OTLP export is disabled.

## Files

- `examples/keeper-bot-v2/package.json`
- `examples/keeper-bot-v2/src/index.ts`
- `docs/OBSERVABILITY.md`
- `docs/OBSERVABILITY_RETROSPECTIVE.md`
