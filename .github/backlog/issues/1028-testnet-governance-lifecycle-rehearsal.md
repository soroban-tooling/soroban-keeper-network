---
title: "test(testnet): execute real governance proposal lifecycle end-to-end on testnet"
labels: [contract, testing, intermediate]
epic: E35
wave: 10
depends_on: [1027]
---

## Summary

Execute scripts/testnet-governance-lifecycle.sh against the newly deployed post-audit GovernanceContract, KprsToken, and KeeperRegistry on Stellar Testnet. Exercise token distribution, proposal creation, multi-voter voting, evaluation, timelock queueing, execution, and two-step admin migration.

## Acceptance criteria

- [ ] All transactions from KPRS distribution through create_proposal, vote, queue_proposal, and execute_proposal succeed on Stellar Testnet
- [ ] Timelock rejection before eta and permissionless execution at/after eta are verified on-chain
- [ ] Registry transfer_admin and accept_admin migration completes and direct old-admin calls fail with Unauthorized

## Files

- `scripts/testnet-governance-lifecycle.sh`
- `contracts/governance/src/lib.rs`
- `docs/GOVERNANCE_TESTNET_REPORT.md`
