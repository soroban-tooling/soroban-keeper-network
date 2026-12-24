---
title: "feat(scripts): replace single-contract deploy.sh with multi-contract deployment and wiring suite"
labels: [contract, tooling, enhancement, advanced]
epic: E33
wave: 9
depends_on: []
---

## Summary

scripts/deploy.sh only builds, deploys, and initializes keeper-registry, leaving treasury, governance, governance-token, oracle-client, and condition contracts undeployed and unwired for mainnet. Refactor deployment automation into a modular multi-contract suite that deploys and initializes the full protocol graph in dependency order and wires registry fee_bps/treasury/governance links cleanly.

## Acceptance criteria

- [ ] Deployment scripts support deploying individual contracts or the full suite (keeper-registry, treasury, governance, governance-token, oracle-client, and conditions).
- [ ] Initialization parameters (admin, reward token, fee_bps, treasury recipients, governance quorum/timelock) are validated upfront before any RPC write.
- [ ] docs/DEPLOYING.md documents the full multi-contract deployment sequence and required environment inputs.

## Files

- `scripts/deploy.sh`
- `docs/DEPLOYING.md`
- `docs/DEPLOYMENTS.md`
