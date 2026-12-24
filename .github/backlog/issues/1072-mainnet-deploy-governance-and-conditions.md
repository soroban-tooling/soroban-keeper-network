---
title: "ops(mainnet): deploy KPRS token, Governance, and canonical condition contracts to Mainnet"
labels: [contract, oracle, security, advanced]
epic: E36
wave: 10
depends_on: [1058, 1071]
---

## Summary

Deploy KprsToken, GovernanceContract, and canonical condition/verifier contracts (OracleDeviationCondition, PriceThresholdCondition, TimeWindowCondition, TaskBoundVerifier) to Stellar Mainnet. Verify initialization parameters match finalized economic and governance constants before announcing addresses.

## Acceptance criteria

- [ ] KprsToken initializes with finalized mainnet supply and VestingSchedule allocations with no extra mint authority
- [ ] GovernanceContract initializes pointing to mainnet KprsToken, mainnet KeeperRegistry, and finalized voting/timelock/quorum constants
- [ ] Shared condition contracts bind to the official Reflector mainnet oracle address and pass read-only view checks

## Files

- `docs/DEPLOYMENTS.md`
- `docs/GOVERNANCE_DESIGN.md`
- `contracts/conditions/oracle-deviation/src/lib.rs`
