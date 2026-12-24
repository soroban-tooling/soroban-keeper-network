---
title: "refactor(bot-v2): remove legacy bot/*.js directory and JS duplicates after TS consolidation"
labels: [keeper-bot, tooling, intermediate]
epic: E27
wave: 7
depends_on: [0770, 0771, 0772, 0773, 0774, 0775]
---

## Summary

Delete the redundant CommonJS examples/keeper-bot-v2/bot/ directory and update package.json, benchmark scripts, and Dockerfile once all components live cleanly in src/*.ts. Keeping two parallel implementations caused drift in error mapping, loop execution, and config validation.

## Acceptance criteria

- [ ] Remove examples/keeper-bot-v2/bot/*.js and migrate any remaining JS-only tests (competition, spend_ceiling, benchmark) to import dist/ or src/*.ts via Vitest
- [ ] Update examples/keeper-bot-v2/package.json test script and benchmark/benchmark.js to run solely against the compiled TypeScript runtime
- [ ] Verify npm run build, npm run lint, and npm test pass cleanly inside examples/keeper-bot-v2

## Files

- `examples/keeper-bot-v2/package.json`
- `examples/keeper-bot-v2/benchmark/benchmark.js`
- `examples/keeper-bot-v2/Dockerfile`
- `examples/keeper-bot-v2/bot/index.js`
- `examples/keeper-bot-v2/bot/loop.js`
