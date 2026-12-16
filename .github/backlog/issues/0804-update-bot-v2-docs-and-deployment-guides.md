---
title: "docs(bot-v2): update design, operating, and deployment docs for consolidated TypeScript runtime"
labels: [docs, keeper-bot, good-first-issue]
epic: E27
wave: 7
depends_on: [0776, 0791, 0795]
---

## Summary

Update docs/KEEPER_BOT_V2_DESIGN.md, docs/OPERATING_KEEPER_BOT_V2.md, examples/keeper-bot-v2/README.md, and DEPLOYMENT.md to remove references to the deleted bot/*.js files and document SQLite persistence, pending-credit finalization, and vetted-verifier configuration.

## Acceptance criteria

- [ ] Update module paths, CLI commands, and env vars across KEEPER_BOT_V2_DESIGN.md, OPERATING_KEEPER_BOT_V2.md, and DEPLOYMENT.md
- [ ] Update examples/keeper-bot-v2/.env.example with all new v7 config variables (INDEXER_URL, VETTED_VERIFIER_POLICY, SQLite path)
- [ ] Verify markdown link checks pass on all modified docs

## Files

- `docs/KEEPER_BOT_V2_DESIGN.md`
- `docs/OPERATING_KEEPER_BOT_V2.md`
- `examples/keeper-bot-v2/README.md`
- `examples/keeper-bot-v2/DEPLOYMENT.md`
- `examples/keeper-bot-v2/.env.example`
