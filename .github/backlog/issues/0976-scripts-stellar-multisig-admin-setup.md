---
title: "feat(scripts): add Stellar multisig admin account setup and threshold configuration script"
labels: [security, tooling, enhancement, advanced]
epic: E33
wave: 9
depends_on: [0971]
---

## Summary

docs/AUDIT_SCOPE.md and docs/MAINNET_READINESS.md highlight single-key admin custody as a blocker for mainnet slash, pause, and upgrade privileges. Add idempotent Horizon/Stellar CLI scripts to configure M-of-N ed25519 multisig signers on protocol admin and emergency-pause accounts, zeroing master_weight after verifying signer quorum. Output an auditable signer snapshot JSON before and after mutation.

## Acceptance criteria

- [ ] Multisig setup script configures weighted signers, low/medium/high thresholds, and optionally sets master_weight to 0 with --dry-run preview.
- [ ] Script verifies every signer public key is a valid StrKey G... address and prevents lockouts where total weight < high threshold.
- [ ] docs/ADMIN_OPERATIONS.md documents the exact M-of-N signer policy for admin, treasury, and pause roles.

## Files

- `scripts/multisig/setup-multisig.sh`
- `scripts/multisig/verify-signers.sh`
- `docs/ADMIN_OPERATIONS.md`
