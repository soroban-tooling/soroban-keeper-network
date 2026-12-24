---
title: "docs(scripts): publish canonical deployment manifest schema and verified address registry"
labels: [docs, tooling, good-first-issue]
epic: E33
wave: 9
depends_on: [0974, 0980]
---

## Summary

docs/DEPLOYMENTS.md currently lacks a formal schema for multi-contract deployments across testnet and mainnet, making it hard for SDKs, dashboard config, and ops monitors to share one source of truth. Define deployments/schema.json and update docs/DEPLOYMENTS.md with the canonical manifest structure covering contract IDs, WASM SHA-256 hashes, git commit, and multisig admin metadata.

## Acceptance criteria

- [ ] deployments/schema.json validates network, commit, contracts (registry, treasury, governance, token, oracle, conditions), wasm_hashes, and admin_multisig fields.
- [ ] scripts/verify-deployment.sh validates manifests against deployments/schema.json before querying RPC.
- [ ] docs/DEPLOYMENTS.md and docs/MAINNET_READINESS.md link to the canonical manifest convention.

## Files

- `deployments/schema.json`
- `docs/DEPLOYMENTS.md`
- `docs/MAINNET_READINESS.md`
- `scripts/verify-deployment.sh`
