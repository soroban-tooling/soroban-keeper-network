---
title: "feat(indexer): add trusted-proxy X-Forwarded-For client IP extraction for rate limiting"
labels: [indexer, security, enhancement, advanced]
epic: E26
wave: 7
depends_on: [0749]
---

## Summary

Implement trusted-proxy IP extraction in indexer/src/api/rate_limit.rs so deployments behind a reverse proxy or CDN do not collapse every anonymous user into the proxy's IP bucket. Honor X-Forwarded-For right-to-left only when ConnectInfo matches an explicitly configured INDEXER_TRUSTED_PROXIES CIDR list.

## Acceptance criteria

- [ ] Add INDEXER_TRUSTED_PROXIES CIDR list parsing and validation in indexer/src/config.rs
- [ ] Extract client IP from X-Forwarded-For only when peer SocketAddr is in trusted_proxies, ignoring spoofed headers from untrusted peers
- [ ] Add tests verifying trusted proxy forwarding selects real client IP and untrusted client spoofing is ignored

## Files

- `indexer/src/api/rate_limit.rs`
- `indexer/src/config.rs`
