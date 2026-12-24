---
title: "feat(bot-v2): add SQLite persistence adapter alongside PostgreSQL in src/db/client.ts"
labels: [keeper-bot, enhancement, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

Support local SQLite storage in examples/keeper-bot-v2/src/db/client.ts alongside PostgreSQL so single-node operators can persist task state and crash recovery checkpoints without deploying an external Postgres instance, matching docs/KEEPER_BOT_V2_SECURITY_REVIEW.md.

## Acceptance criteria

- [ ] Detect sqlite:// or file paths in DATABASE_URL alongside postgres:// and run equivalent DDL schema migrations
- [ ] Restrict SQLite file permissions to owner read/write only (mode 600) and enable WAL mode per security review requirements
- [ ] Ensure zero secret/credential columns exist in schema.ts and verify test/db.test.ts runs against both SQLite and Postgres mocks

## Files

- `examples/keeper-bot-v2/src/db/client.ts`
- `examples/keeper-bot-v2/src/db/schema.ts`
- `examples/keeper-bot-v2/test/db.test.ts`
- `examples/keeper-bot-v2/package.json`
