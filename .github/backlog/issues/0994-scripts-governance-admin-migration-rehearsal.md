---
title: "feat(scripts): add governance admin migration and verification rehearsal script for mainnet"
labels: [contract, security, tooling, advanced]
epic: E33
wave: 9
depends_on: [0978, 0980]
---

## Summary

docs/AUDIT_SCOPE.md notes that transfer_admin from a deployer or multisig account to the governance contract is irreversible, making misconfigured governance token distribution or timelock parameters fatal. Create scripts/migrate-admin-to-governance.sh to verify KPRS supply distribution, quorum/threshold sanity, timelock delay, and test-proposal simulation before building the multisig transfer_admin XDR.

## Acceptance criteria

- [ ] migrate-admin-to-governance.sh validates governance contract token link, registry link, non-zero circulating KPRS supply, and timelock bounds before generating transfer_admin XDR.
- [ ] Script enforces a dry-run simulation of a benign governance proposal check against the target governance contract.
- [ ] Mainnet execution refuses raw secret keys and outputs unsigned multisig XDR for hardware approval.

## Files

- `scripts/migrate-admin-to-governance.sh`
- `scripts/testnet-governance-lifecycle.sh`
- `docs/GOVERNANCE_DESIGN.md`
