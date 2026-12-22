---
title: "fix(ops): fail fast on unknown NETWORK value in ops/src/rpc.mjs instead of silent testnet fallback"
labels: [observability, bug, security, good-first-issue]
epic: E32
wave: 9
depends_on: []
---

## Summary

resolveNetwork in ops/src/rpc.mjs returns testnet whenever isNetworkName(network) is false, silently masking typos such as NETWORK=mainet or NETWORK=prod and pointing mainnet monitors or canaries at testnet. Fail fast with an explicit Error listing NETWORK_NAMES whenever a non-empty unknown network string is supplied, defaulting to testnet only when undefined.

## Acceptance criteria

- [ ] resolveNetwork(undefined) defaults to testnet while any invalid non-empty string throws an Error listing valid network names.
- [ ] ops/canary/index.mjs and ops/contract-monitor/index.mjs exit non-zero at startup on invalid NETWORK env values.
- [ ] Unit tests verify valid presets (testnet, futurenet, mainnet) and error behavior on invalid names.

## Files

- `ops/src/rpc.mjs`
- `ops/canary/index.mjs`
- `ops/contract-monitor/index.mjs`
- `ops/test/rpc.test.mjs`
