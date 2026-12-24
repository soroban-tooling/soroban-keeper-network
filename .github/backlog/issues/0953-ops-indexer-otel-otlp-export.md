---
title: "feat(ops): add optional OpenTelemetry OTLP trace export to Rust indexer"
labels: [observability, indexer, enhancement, advanced]
epic: E32
wave: 9
depends_on: []
---

## Summary

As noted in docs/OBSERVABILITY_RETROSPECTIVE.md, the Rust indexer emits local tracing spans for ingest passes and API requests without external OpenTelemetry export. Add optional OTLP trace export using tracing-opentelemetry and opentelemetry-otlp activated only when OTEL_EXPORTER_OTLP_ENDPOINT is set, keeping zero runtime overhead when disabled. Scrub API keys and secret headers from exported span attributes.

## Acceptance criteria

- [ ] When OTEL_EXPORTER_OTLP_ENDPOINT is configured, indexer exports ingest and HTTP request spans over OTLP with configurable sampling ratio.
- [ ] When OTEL_EXPORTER_OTLP_ENDPOINT is unset, indexer boots and runs normally with zero external collector dependency.
- [ ] Tests verify span attribute redaction and graceful shutdown flushing pending trace batches.

## Files

- `indexer/Cargo.toml`
- `indexer/src/main.rs`
- `docs/OBSERVABILITY.md`
- `docs/OBSERVABILITY_RETROSPECTIVE.md`
