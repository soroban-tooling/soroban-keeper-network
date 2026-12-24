---
title: "docs(security): publish mainnet reproducible WASM contract verification guide"
labels: [docs, security, contract, intermediate]
epic: E37
wave: 10
depends_on: [1070, 1080]
---

## Summary

External auditors, integrators, and keepers need a self-contained guide to verify that the live Stellar Mainnet contract WASMs match the tagged open-source repository commit. Create docs/CONTRACT_VERIFICATION.md detailing Rust toolchain pinning, scripts/optimize.sh execution, SHA-256 comparison, and stellar contract fetch commands.

## Acceptance criteria

- [ ] docs/CONTRACT_VERIFICATION.md documents exact commands to fetch deployed mainnet WASM hashes from Soroban RPC and compare against local reproducible builds
- [ ] Instructions cover KeeperRegistry, Treasury, Governance, KprsToken, and all condition contracts
- [ ] Verified third-party dry run of the commands matches every hash listed in docs/DEPLOYMENTS.md

## Files

- `docs/CONTRACT_VERIFICATION.md`
- `docs/DEPLOYING.md`
- `scripts/optimize.sh`
- `rust-toolchain.toml`
