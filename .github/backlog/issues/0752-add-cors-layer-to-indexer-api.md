---
title: "feat(indexer): add configurable tower-http CorsLayer middleware to API router"
labels: [indexer, enhancement, dashboard, good-first-issue]
epic: E26
wave: 7
depends_on: []
---

## Summary

Wire tower_http::cors::CorsLayer (already enabled via tower-http features in indexer/Cargo.toml) into indexer/src/api/mod.rs driven by INDEXER_CORS_ORIGINS. Without CORS headers, browser dashboards hosted on a separate origin cannot query /v1 REST endpoints.

## Acceptance criteria

- [ ] Add allowed_origins configuration field parsed from INDEXER_CORS_ORIGINS in indexer/src/config.rs (defaulting to restrictive/no-wildcard)
- [ ] Attach CorsLayer in api::router_with_limiter allowing GET, OPTIONS, and X-API-Key/Authorization headers
- [ ] Add router tests verifying Access-Control-Allow-Origin headers for allowed origins and rejection for disallowed origins

## Files

- `indexer/src/api/mod.rs`
- `indexer/src/config.rs`
