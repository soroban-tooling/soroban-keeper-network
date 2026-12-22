---
title: "security(ops): remove hardcoded admin Grafana password default in ops/docker-compose.yml"
labels: [observability, security, bug, good-first-issue]
epic: E32
wave: 9
depends_on: []
---

## Summary

ops/docker-compose.yml sets GF_SECURITY_ADMIN_PASSWORD: ${GRAFANA_ADMIN_PASSWORD:-admin}, allowing the local/production Grafana UI to boot with a trivial default password if the environment variable is unset. Replace the insecure :-admin fallback with a required variable check (:?GRAFANA_ADMIN_PASSWORD must be set) or compose secrets file, and document an .env.example template.

## Acceptance criteria

- [ ] ops/docker-compose.yml contains no hardcoded admin password fallback and refuses to start Grafana without GRAFANA_ADMIN_PASSWORD.
- [ ] ops/.env.example documents required observability stack environment variables safely with placeholder guidance.
- [ ] ops/scripts/check-stack.mjs warns or fails cleanly when required Compose credentials are absent.

## Files

- `ops/docker-compose.yml`
- `ops/scripts/check-stack.mjs`
- `docs/OBSERVABILITY.md`
