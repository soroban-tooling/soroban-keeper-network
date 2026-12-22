---
title: "security(dashboard): verify dashboard CSP headers, XSS sanitization, and network guards"
labels: [security, dashboard, testing, intermediate]
epic: E34
wave: 9
depends_on: []
---

## Summary

apps/dashboard/index.html defines a strict Content-Security-Policy and renders user-supplied task calldata, verifier addresses, and indexer event payloads. Perform a security re-verification of CSP directives, React escaping against XSS in task/calldata previews, and Freighter network-passphrase mismatch blocking.

## Acceptance criteria

- [ ] CSP policy in apps/dashboard/index.html blocks inline scripts, remote script origins, and object embeds without breaking Vite production builds
- [ ] Unit and E2E tests verify adversarial calldata/event strings render safely without HTML injection
- [ ] docs/DASHBOARD_SECURITY_REVIEW.md records the verified mainnet-safe CSP and wallet-signing checks

## Files

- `apps/dashboard/index.html`
- `docs/DASHBOARD_SECURITY_REVIEW.md`
- `apps/dashboard/src/App.tsx`
- `apps/dashboard/e2e/`
