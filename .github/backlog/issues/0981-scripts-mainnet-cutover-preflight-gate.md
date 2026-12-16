---
title: "feat(scripts): add mainnet pre-cutover parameter and readiness verification gate"
labels: [security, tooling, correctness, intermediate]
epic: E33
wave: 9
depends_on: [0977, 0980]
---

## Summary

docs/AUDIT_SCOPE.md warns that reputation_floor must remain 0 until self-dealing mitigations ship, and docs/MAINNET_READINESS.md requires strict parameter bounds and TTL headroom before opening mainnet to user funds. Add scripts/mainnet-preflight.sh to check live contract parameters (reputation_floor == 0, bounded fee_bps, min_stake, dispute_window, treasury shares sum, multisig admin, and instance TTL) and emit a signed-off readiness report.

## Acceptance criteria

- [ ] mainnet-preflight.sh asserts reputation_floor == 0, non-zero min_stake/min_reward, multisig admin verified, and sufficient contract TTL.
- [ ] Outputs a machine-readable JSON readiness report suitable for attaching to release sign-off evidence.
- [ ] Exits non-zero if any mainnet safety invariant or parameter guard fails.

## Files

- `scripts/mainnet-preflight.sh`
- `docs/MAINNET_READINESS.md`
- `docs/UPGRADE_CHECKLIST.md`
