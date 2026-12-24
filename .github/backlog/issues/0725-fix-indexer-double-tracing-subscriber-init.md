---
title: "fix(indexer): remove duplicate tracing_subscriber init causing startup panic"
labels: [indexer, bug, correctness, good-first-issue]
epic: E26
wave: 7
depends_on: []
---

## Summary

Fix the guaranteed startup panic in indexer/src/main.rs where tracing_subscriber::registry()...init() is called twice consecutively: once inside the log_format match block and again immediately after configuring OpenTelemetryLayer. Merge Human/Json formatting and the optional OTLP layer into a single global subscriber initialization.

## Acceptance criteria

- [ ] Compose Human or Json fmt layer together with optional OpenTelemetryLayer in one single tracing_subscriber::registry().init() call
- [ ] Verify keeper-indexer binary starts cleanly in both INDEXER_LOG_FORMAT=human and json modes with and without INDEXER_OTLP_ENDPOINT
- [ ] Add a process startup smoke test in indexer/tests/service_process.rs verifying exit does not occur from subscriber initialization

## Files

- `indexer/src/main.rs`
- `indexer/tests/service_process.rs`
