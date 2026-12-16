---
title: "ops(testnet): rehearse multisig admin key ceremony and threshold signing"
labels: [security, contract, tooling, advanced]
epic: E35
wave: 10
depends_on: [1026]
---

## Summary

Mainnet readiness requires Registry and Treasury admins to be controlled by an M-of-N Stellar multisig rather than a single Ed25519 key. Configure a multi-signer testnet admin account, rehearse offline XDR threshold signing across independent signers, and document a redacted ceremony record.

## Acceptance criteria

- [ ] Testnet admin account has M-of-N signers and high/med/low thresholds configured and verified via Horizon/RPC query
- [ ] Single-signer submission is rejected by Stellar network while threshold M-of-N signed XDR succeeds
- [ ] Redacted ceremony log, threshold query output, and initialization tx are archived for docs/MAINNET_READINESS.md

## Files

- `docs/ADMIN_OPERATIONS.md`
- `docs/ACCESS_CONTROL_MATRIX.md`
- `docs/MAINNET_READINESS.md`
