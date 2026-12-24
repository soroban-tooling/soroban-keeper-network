---
title: "security(keeper-bot): re-verify keeper-bot-v2 secret hygiene and metrics isolation"
labels: [security, keeper-bot, testing, intermediate]
epic: E34
wave: 9
depends_on: []
---

## Summary

examples/keeper-bot-v2 handles operator signing keys, persistent SQLite/Postgres state, and a Prometheus /metrics endpoint. Perform a post-change security re-verification confirming loopback/UNIX socket defaults, secret redaction in crash logs, encrypted state permissions, and absence of raw calldata in telemetry labels.

## Acceptance criteria

- [ ] examples/keeper-bot-v2/src/key-hygiene.test.ts and metrics isolation tests pass on the release candidate
- [ ] Prometheus /metrics rejects unauthenticated non-loopback scrapes unless explicit auth token is configured
- [ ] docs/KEEPER_BOT_V2_SECURITY_REVIEW.md is updated with final verification commit and checklist results

## Files

- `docs/KEEPER_BOT_V2_SECURITY_REVIEW.md`
- `examples/keeper-bot-v2/src/config.ts`
- `examples/keeper-bot-v2/src/metrics.ts`
- `examples/keeper-bot-v2/src/key-hygiene.test.ts`
