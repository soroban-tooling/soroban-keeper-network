---
title: "fix(dashboard): update CSP connect-src for mainnet RPC, wss streams, and enforce SRI checks"
labels: [dashboard, security, bug, intermediate]
epic: E31
wave: 8
depends_on: [0929]
---

## Summary

The Content-Security-Policy meta tag in apps/dashboard/index.html allows https://*.soroban-rpc.com (with hyphen) and ws://localhost:*, blocking https://mainnet.sorobanrpc.com (no hyphen) and production wss:// indexer streams on mainnet. Update CSP connect-src to allow configured RPC and wss:// origins without weakening script-src, and add build-time Subresource Integrity (SRI) verification for bundled scripts and stylesheets.

## Acceptance criteria

- [ ] apps/dashboard/index.html CSP permits https://mainnet.sorobanrpc.com, https://*.stellar.org, and secure wss:// connections while keeping object-src none and script-src self.
- [ ] Production builds generate or verify integrity hashes on emitted module script tags in dist/index.html.
- [ ] Playwright E2E tests assert zero CSP violation console errors on both testnet and mainnet configurations.

## Files

- `apps/dashboard/index.html`
- `apps/dashboard/vite.config.ts`
- `apps/dashboard/e2e/dashboard.spec.ts`
