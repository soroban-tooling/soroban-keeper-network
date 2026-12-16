---
title: "feat(scripts): add protocol contract instance and WASM TTL renewal automation script"
labels: [contract, tooling, enhancement, intermediate]
epic: E33
wave: 9
depends_on: [0964, 0973]
---

## Summary

Contract instances and uploaded WASM bytecode on Soroban expire into archival if their persistent TTLs are not extended periodically, causing RPC simulations and keeper bots to fail until restored. Add scripts/renew-protocol-ttl.sh to inspect remaining instance and code TTLs across all deployed manifest contracts and build or submit extend_ttl / ExtendFootprintTtl transactions when below threshold.

## Acceptance criteria

- [ ] renew-protocol-ttl.sh reads contract IDs from a deployment manifest and reports remaining instance and WASM code TTL ledgers.
- [ ] When remaining TTL is below --min-ttl-ledgers, the script submits (with named identity) or exports unsigned XDR for TTL extension.
- [ ] Supports --dry-run check mode suitable for scheduled CI or cron monitoring.

## Files

- `scripts/renew-protocol-ttl.sh`
- `ops/src/rpc.mjs`
- `docs/ARCHITECTURE.md`
