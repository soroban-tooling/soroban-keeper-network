---
title: "feat(scripts): add contract upgrade and staged rollback automation with WASM hash verification"
labels: [contract, security, tooling, advanced]
epic: E33
wave: 9
depends_on: [0972, 0978]
---

## Summary

docs/CONTRACT_MIGRATIONS.md and docs/UPGRADE_CHECKLIST.md describe manual upgrade steps without executable automation for uploading new WASMs, snapshotting previous WASM hashes, executing multisig upgrades, and preparing rollback XDRs. Implement an upgrade-contract script that records the current on-chain WASM hash, verifies the candidate WASM checksum, generates upgrade and rollback XDRs, and runs post-upgrade view smoke checks.

## Acceptance criteria

- [ ] Upgrade script fetches and records the live contract WASM hash into a rollback snapshot before proposing an upgrade.
- [ ] Post-upgrade verification asserts contract version() incremented as expected and core read-only views decode without storage layout errors.
- [ ] A rollback command builds an unsigned XDR restoring the recorded prior WASM hash.

## Files

- `scripts/upgrade-contract.sh`
- `docs/CONTRACT_MIGRATIONS.md`
- `docs/UPGRADE_CHECKLIST.md`
