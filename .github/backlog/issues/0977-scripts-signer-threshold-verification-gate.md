---
title: "feat(scripts): add pre-flight signer threshold and custody verification gate"
labels: [security, tooling, correctness, intermediate]
epic: E33
wave: 9
depends_on: [0976]
---

## Summary

Before transferring contract admin or deploying on mainnet, operators must verify that the target ADMIN_ADDRESS is actually a properly configured multisig account rather than a single hot key with master weight active. Build a standalone verification script that fetches the account from Horizon, asserts master_weight == 0, verifies low/med/high thresholds meet policy minimums, and integrates with deploy.sh and upgrade scripts.

## Acceptance criteria

- [ ] verify-signers.sh queries Horizon account signers and fails non-zero if master weight is non-zero or threshold is below the required quorum.
- [ ] Mainnet deployments and admin transfers invoke verify-signers.sh automatically unless explicitly bypassed on testnet.
- [ ] Tests using mocked Horizon JSON responses validate detection of under-threshold or active-master-key accounts.

## Files

- `scripts/multisig/verify-signers.sh`
- `scripts/deploy.sh`
- `docs/UPGRADE_CHECKLIST.md`
