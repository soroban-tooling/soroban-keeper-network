---
title: "docs(mainnet): update docs/DEPLOYING.md and docs/ADMIN_OPERATIONS.md for mainnet"
labels: [docs, tooling, intermediate]
epic: E37
wave: 10
depends_on: [1071, 1080]
---

## Summary

docs/DEPLOYING.md and docs/ADMIN_OPERATIONS.md need post-rehearsal updates reflecting mainnet multisig signing, governance-gated parameter changes, and final v7 view/admin verification queries. Incorporate exact commands learned from the testnet multisig ceremony and mainnet deployment.

## Acceptance criteria

- [ ] docs/DEPLOYING.md documents mainnet deployment confirmation gates, WASM hash verification, and companion contract initialization
- [ ] docs/ADMIN_OPERATIONS.md covers multisig XDR preparation, signing, and governance proposal parity for every admin entry point
- [ ] All CLI command flags match packages/cli/src/ actual option definitions

## Files

- `docs/DEPLOYING.md`
- `docs/ADMIN_OPERATIONS.md`
