---
title: "ops(testnet): deploy governance, KPRS token, conditions, and verifiers to testnet"
labels: [contract, oracle, docs, intermediate]
epic: E35
wave: 10
depends_on: [1026]
---

## Summary

A complete dress rehearsal requires live testnet instances of KprsToken, GovernanceContract, OracleDeviationCondition, PriceThresholdCondition, TimeWindowCondition, and TaskBoundVerifier. Deploy and initialize each contract against the testnet Reflector oracle and record all addresses in docs/DEPLOYMENTS.md.

## Acceptance criteria

- [ ] KprsToken and GovernanceContract are deployed and linked to the testnet KeeperRegistry address
- [ ] All three condition contracts and TaskBoundVerifier are deployed and verified via read-only view queries
- [ ] docs/DEPLOYMENTS.md contains verified contract IDs, WASM hashes, and initialization transactions for every contract

## Files

- `docs/DEPLOYMENTS.md`
- `contracts/governance/src/lib.rs`
- `contracts/governance-token/src/lib.rs`
- `contracts/verifiers/task-bound/src/lib.rs`
