---
title: "fix(scripts): fix unused DEPLOYER_SECRET_KEY, hardcoded gov-deployer, and macOS shasum portability"
labels: [tooling, bug, good-first-issue]
epic: E33
wave: 9
depends_on: [0974]
---

## Summary

scripts/testnet-governance-lifecycle.sh checks DEPLOYER_SECRET_KEY even though every stellar CLI call ignores it and hardcodes --source gov-deployer, and calls Linux-only sha256sum which fails on macOS developer machines. Replace the dead DEPLOYER_SECRET_KEY check with a configurable DEPLOYER_IDENTITY (defaulting to gov-deployer) validated via stellar keys show, and add a portable sha256sum / shasum -a 256 helper.

## Acceptance criteria

- [ ] testnet-governance-lifecycle.sh removes the unused DEPLOYER_SECRET_KEY requirement and checks the configured DEPLOYER_IDENTITY alias instead.
- [ ] WASM SHA-256 hashing works identically on Linux (sha256sum) and macOS (shasum -a 256).
- [ ] Testnet network guard continues rejecting non-testnet passphrases or RPC endpoints.

## Files

- `scripts/testnet-governance-lifecycle.sh`
- `docs/GOVERNANCE_DESIGN.md`
