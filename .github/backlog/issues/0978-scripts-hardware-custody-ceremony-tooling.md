---
title: "feat(scripts): add hardware custody and air-gapped multisig XDR ceremony tooling"
labels: [security, cli, tooling, advanced]
epic: E33
wave: 9
depends_on: [0905, 0977]
---

## Summary

Executing multisig admin calls (transfer_admin, upgrade, set_fee_bps, slash, sweep_fees) across distributed hardware-wallet signers requires deterministic transaction building, signature collection, and offline verification. Create ceremony helper scripts wrapping skn --unsigned-xdr and Stellar transaction envelope assembly to inspect decoded Soroban HostFunction arguments before each signer approves and to combine signatures cleanly.

## Acceptance criteria

- [ ] Ceremony build script produces deterministic unsigned XDR with sufficient Soroban resource fees and sequence-number headroom for multi-party signing.
- [ ] Inspection helper decodes and prints target contract ID, method name, and ScVal arguments for independent signer verification.
- [ ] Combine-and-submit script verifies collected signature weights meet the account threshold prior to RPC broadcast.

## Files

- `scripts/multisig/build-tx.sh`
- `scripts/multisig/combine-and-submit.sh`
- `packages/cli/src/keys.ts`
- `docs/ADMIN_OPERATIONS.md`
