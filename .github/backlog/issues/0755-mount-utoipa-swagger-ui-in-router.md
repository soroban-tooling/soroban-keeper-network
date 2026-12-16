---
title: "feat(indexer): mount utoipa-swagger-ui docs route behind configurable toggle"
labels: [indexer, docs, enhancement, good-first-issue]
epic: E26
wave: 7
depends_on: []
---

## Summary

Mount SwaggerUi from the already-declared utoipa-swagger-ui dependency in indexer/src/api/mod.rs (or gate it behind INDEXER_ENABLE_SWAGGER_UI) so the dependency is actively used rather than unused bloat. Serve interactive OpenAPI docs at /docs pointing at /v1/openapi.json.

## Acceptance criteria

- [ ] Serve SwaggerUi at /docs and raw OpenAPI spec at /v1/openapi.json when enabled via Config
- [ ] Ensure /docs and /v1/openapi.json respect existing rate limiting and do not require an API key
- [ ] Test that GET /docs and GET /v1/openapi.json return HTTP 200 when enabled and 404 when disabled

## Files

- `indexer/src/api/mod.rs`
- `indexer/src/config.rs`
- `indexer/Cargo.toml`
