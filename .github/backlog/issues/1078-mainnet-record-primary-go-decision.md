---
title: "ops(mainnet): record primary release-owner GO decision and launch manifest"
labels: [security, docs, intermediate]
epic: E36
wave: 10
depends_on: [1077]
---

## Summary

Once all technical, security, and operational checks in docs/MAINNET_READINESS.md are satisfied, the designated release owner must formally record the GO decision. Record the release commit SHA, all deployed mainnet contract IDs, multisig address, network parameters, and exact UTC launch timestamp.

## Acceptance criteria

- [ ] Release owner signs the Launch Decision section in docs/MAINNET_READINESS.md with complete network and contract metadata
- [ ] Recorded contract IDs and WASM hashes match live mainnet Horizon/RPC queries and docs/DEPLOYMENTS.md
- [ ] UTC launch time and hypercare window are explicitly documented

## Files

- `docs/MAINNET_READINESS.md`
- `docs/DEPLOYMENTS.md`
