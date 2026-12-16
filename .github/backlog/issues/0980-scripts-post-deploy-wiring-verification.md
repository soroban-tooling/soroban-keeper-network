---
title: "feat(scripts): add post-deployment cross-contract verification and smoke check script"
labels: [contract, testing, tooling, intermediate]
epic: E33
wave: 9
depends_on: [0970, 0974]
---

## Summary

After deploying keeper-registry, treasury, governance, governance-token, oracle-client, and conditions, operators lack an automated check confirming every contract is initialized, points to the expected peers, and matches release WASM hashes. Create scripts/verify-deployment.sh taking a deployment manifest and validating on-chain WASM hashes, admin addresses, token addresses, and read-only view responses.

## Acceptance criteria

- [ ] verify-deployment.sh reads a deployment manifest and checks live contract WASM hashes against expected SHA-256 values.
- [ ] Script verifies registry admin(), reward_token(), fee_bps(), treasury recipients sum to 10,000 bps, and governance token/registry links.
- [ ] Exits non-zero with a per-contract diff summary if any wiring parameter mismatches.

## Files

- `scripts/verify-deployment.sh`
- `docs/DEPLOYMENTS.md`
- `docs/MAINNET_READINESS.md`
