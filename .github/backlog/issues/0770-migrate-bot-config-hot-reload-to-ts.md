---
title: "refactor(bot-v2): migrate hot-reload config helpers from bot/config.js into src/config.ts"
labels: [keeper-bot, enhancement, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

Consolidate the split-brain configuration modules by porting hot-reload diffing, secret redaction (_safeDisplayValue), and runtime-updatable parameter validation from examples/keeper-bot-v2/bot/config.js into examples/keeper-bot-v2/src/config.ts.

## Acceptance criteria

- [ ] Port reloadable config diffing and secret-safe logging into examples/keeper-bot-v2/src/config.ts
- [ ] Ensure restart-required fields (signing keys, RPC URL, registry ID, database URL) are flagged without hot-swapping
- [ ] Migrate assertions from test/config.test.js into test/config.test.ts and pass vitest

## Files

- `examples/keeper-bot-v2/src/config.ts`
- `examples/keeper-bot-v2/bot/config.js`
- `examples/keeper-bot-v2/test/config.test.ts`
