---
title: "feat(dashboard): support runtime config injection for mainnet contract IDs and RPC URLs"
labels: [dashboard, enhancement, tooling, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

apps/dashboard/src/config.tsx reads VITE_MAINNET_* variables strictly at Vite compile time, forcing separate builds per environment and leaving mainnet contract IDs empty in GitHub Pages builds. Add optional runtime /config.json bootstrap loading before mounting React, validating StrKey contract IDs and HTTPS/WSS URLs. Default to explicit warning banners if mainnet configuration is incomplete.

## Acceptance criteria

- [ ] main.tsx loads optional /config.json overrides before rendering NetworkProvider while falling back cleanly to import.meta.env defaults.
- [ ] Invalid contract IDs or non-HTTPS mainnet RPC URLs in runtime config fail validation with a visible configuration banner.
- [ ] Unit tests cover runtime override precedence over Vite build-time env variables.

## Files

- `apps/dashboard/src/config.tsx`
- `apps/dashboard/src/main.tsx`
- `apps/dashboard/index.html`
- `.github/workflows/dashboard-deploy.yml`
