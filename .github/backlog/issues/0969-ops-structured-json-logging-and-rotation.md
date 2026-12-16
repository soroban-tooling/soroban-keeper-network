---
title: "feat(ops): add secret-redacted structured JSON logging and log rotation for ops services"
labels: [observability, security, enhancement, good-first-issue]
epic: E32
wave: 9
depends_on: [0946]
---

## Summary

ops/canary/index.mjs and ops/contract-monitor/index.mjs emit plain console.log/console.error strings without timestamps, structured fields, or secret-redaction guarantees, and ops/docker-compose.yml has no container log-size caps. Add a lightweight JSON logger shared by ops services that scrubs Stellar S... seeds and bearer tokens, and configure json-file max-size/max-file limits in docker-compose.yml.

## Acceptance criteria

- [ ] Canary and contract-monitor emit structured JSON log lines (timestamp, level, service, msg) when LOG_FORMAT=json.
- [ ] Any Stellar secret seed or auth token accidentally included in an error message is redacted before writing to stdout/stderr.
- [ ] ops/docker-compose.yml sets bounded logging options across services.

## Files

- `ops/canary/index.mjs`
- `ops/contract-monitor/index.mjs`
- `ops/docker-compose.yml`
- `docs/OBSERVABILITY.md`
