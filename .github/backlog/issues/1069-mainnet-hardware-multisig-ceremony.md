---
title: "ops(mainnet): execute mainnet hardware-custody multisig creation and recovery test"
labels: [security, contract, tooling, advanced]
epic: E36
wave: 10
depends_on: [1032, 1068]
---

## Summary

Establish the production Stellar Mainnet M-of-N multisig admin account backed by hardware wallets or managed custody across independent signers. Verify signer public keys, weight thresholds, and a non-destructive backup/recovery check for each signer before deploying contracts.

## Acceptance criteria

- [ ] Mainnet multisig account is funded, configured with M-of-N thresholds, and verified on Stellar Horizon
- [ ] Each signer confirms hardware/custody possession and completes a verified recovery seed drill
- [ ] Redacted ceremony transcript and live Horizon signer query snapshot are archived for docs/MAINNET_READINESS.md

## Files

- `docs/MAINNET_READINESS.md`
- `docs/ADMIN_OPERATIONS.md`
- `docs/ACCESS_CONTROL.md`
