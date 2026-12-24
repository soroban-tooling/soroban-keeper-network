---
title: "feat(verifier): implement Reflector oracle-update reference verifier contract"
labels: [contract, oracle, enhancement, advanced]
epic: E25
wave: 6
depends_on: []
---

## Summary

Build the Reflector oracle-update reference verifier in contracts/verifiers/oracle/src/lib.rs implementing IKeeperVerifier. The verifier decodes an asset symbol, expected price/timestamp bounds, and oracle address from proof, queries the Reflector oracle via contracts/oracle-client, and confirms the keeper updated or attested fresh on-chain price data.

## Acceptance criteria

- [ ] Create contracts/verifiers/oracle/Cargo.toml and src/lib.rs implementing verify(env, task_id, keeper, proof) -> bool
- [ ] Use try_invoke_contract or safe OracleClient calls to verify oracle price timestamp and asset match proof claims bound to task_id and keeper
- [ ] Return false without trapping on malformed proofs, missing prices, or panicking oracle contracts

## Files

- `contracts/verifiers/oracle/Cargo.toml`
- `contracts/verifiers/oracle/src/lib.rs`
- `contracts/oracle-client/src/lib.rs`
