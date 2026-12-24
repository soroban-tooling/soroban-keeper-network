---
title: "fix(ops): preserve signer option in buildRegistryClient in ops/src/rpc.mjs"
labels: [observability, bug, correctness, good-first-issue]
epic: E32
wave: 9
depends_on: []
---

## Summary

In ops/src/rpc.mjs, buildRegistryClient destructures only { contractId, network, rpcUrl, server, warn } and omits signer when constructing KeeperRegistryClient. Although ops/canary/index.mjs passes signer: keypairSigner(keypair), the canary client ends up signerless and fails every registerTask transaction in production. Forward signer through buildRegistryClient and verify with unit tests.

## Acceptance criteria

- [ ] buildRegistryClient in ops/src/rpc.mjs accepts an optional signer parameter and passes it to new KeeperRegistryClient(...).
- [ ] Contract monitor continues to omit signer while canary retains its keypairSigner instance.
- [ ] Unit tests in ops/test/ assert signer propagation for canary and absence for read-only monitor.

## Files

- `ops/src/rpc.mjs`
- `ops/canary/index.mjs`
- `ops/test/rpc.test.mjs`
