---
title: "test(dashboard): expand Playwright E2E suite for mainnet switching, staking, and error states"
labels: [dashboard, testing, intermediate]
epic: E31
wave: 8
depends_on: [0916, 0917, 0925, 0927]
---

## Summary

apps/dashboard/e2e/dashboard.spec.ts currently exercises only two happy-path flows (/tasks and /register) on testnet with a stubbed Freighter extension. Expand the Playwright suite to cover network switching between testnet and mainnet, AdminPage/TreasuryPage unconfigured and RPC failure states, Staking/Governance page interactions, and automated axe-core WCAG accessibility checks across all routes.

## Acceptance criteria

- [ ] dashboard.spec.ts runs end-to-end flows for /tasks, /tasks/:id, /keepers/:id, /staking, /governance, /treasury, /admin, and /register.
- [ ] Tests assert zero console errors, zero CSP errors, and zero critical/serious axe-core accessibility violations across light and dark themes.
- [ ] npm run test:e2e passes reliably in CI against a built vite preview server.

## Files

- `apps/dashboard/e2e/dashboard.spec.ts`
- `apps/dashboard/playwright.config.ts`
- `apps/dashboard/package.json`
