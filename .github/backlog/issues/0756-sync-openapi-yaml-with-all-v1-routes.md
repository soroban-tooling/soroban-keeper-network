---
title: "fix(indexer): register all v1 handlers in ApiDoc and regenerate indexer/openapi.yaml"
labels: [indexer, docs, correctness, good-first-issue]
epic: E26
wave: 7
depends_on: [0741, 0743, 0745]
---

## Summary

Update #[derive(OpenApi)] in indexer/src/api/mod.rs to include all newly added staking, dispute, verifier, treasury, and governance endpoints alongside /feeds/open-tasks, and run generate-openapi to synchronize indexer/openapi.yaml.

## Acceptance criteria

- [ ] Register every new REST handler and schema type in ApiDoc paths and components
- [ ] Run cargo run -p keeper-indexer --bin generate-openapi and commit updated indexer/openapi.yaml
- [ ] Verify openapi_is_current test in indexer/src/api/mod.rs passes cleanly

## Files

- `indexer/src/api/mod.rs`
- `indexer/openapi.yaml`
- `indexer/src/bin/generate-openapi.rs`
