---
title: "feat(ci): add hardened multi-arch Docker image and GHCR workflow for operator dashboard"
labels: [dashboard, security, tooling, intermediate]
epic: E33
wave: 9
depends_on: [0929, 0930]
---

## Summary

While GitHub Pages serves preview/public builds via dashboard-deploy.yml, self-hosted mainnet operators need a reproducible, hardened container image supporting runtime /config.json injection and strict security headers. Add apps/dashboard/Dockerfile serving static Vite assets from a non-root unprivileged nginx/caddy image with CSP/HSTS headers and publish multi-arch manifests to GHCR.

## Acceptance criteria

- [ ] apps/dashboard/Dockerfile runs unprivileged on a non-privileged port, serves dist/ assets, and supports mounting runtime /config.json.
- [ ] nginx/caddy configuration enforces X-Frame-Options, X-Content-Type-Options, Referrer-Policy, and matching CSP headers.
- [ ] .github/workflows/dashboard-image.yml builds linux/amd64,linux/arm64 images, runs Trivy scan, and pushes on release tags.

## Files

- `apps/dashboard/Dockerfile`
- `apps/dashboard/nginx.conf`
- `.github/workflows/dashboard-image.yml`
