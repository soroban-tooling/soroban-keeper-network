---
title: "test(e2e): run Playwright dashboard E2E suite against live testnet stack"
labels: [dashboard, testing, intermediate]
epic: E35
wave: 10
depends_on: [1026, 1046]
---

## Summary

apps/dashboard/e2e/ must be validated against the real post-audit v7 KeeperRegistry, Treasury, and live testnet indexer rather than mocked responses alone. Execute Playwright browser tests covering task creation simulation, task filters, keeper leaderboard, staking views, and wrong-network wallet warnings.

## Acceptance criteria

- [ ] All Playwright specs in apps/dashboard/e2e/ pass against the live testnet deployment
- [ ] Dashboard displays v7 contract parameters, condition addresses, and pending dispute rewards accurately
- [ ] Bundle size check against apps/dashboard/bundle-size-baseline.json passes without unexpected bloat

## Files

- `apps/dashboard/playwright.config.ts`
- `apps/dashboard/e2e/`
- `apps/dashboard/src/config.tsx`
