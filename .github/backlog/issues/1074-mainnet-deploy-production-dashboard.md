---
title: "ops(mainnet): configure and publish production dashboard for Stellar Mainnet"
labels: [dashboard, security, tooling, intermediate]
epic: E36
wave: 10
depends_on: [1072, 1073]
---

## Summary

Configure apps/dashboard/src/config.tsx with the live Stellar Mainnet contract IDs, mainnet indexer URL, and Public Global Stellar Network passphrase. Publish the static production build behind verified CSP headers and confirm wallet network-guard behavior.

## Acceptance criteria

- [ ] Production dashboard loads live mainnet registry/treasury/governance state from mainnet RPC and indexer
- [ ] Served HTTP headers enforce strict Content-Security-Policy matching apps/dashboard/index.html
- [ ] Switching Freighter to Testnet triggers the wrongNetwork alert and disables all write signing actions

## Files

- `apps/dashboard/src/config.tsx`
- `apps/dashboard/index.html`
- `apps/dashboard/vite.config.ts`
- `docs/DASHBOARD.md`
