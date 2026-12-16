---
title: "feat(scripts): add emergency pause and recovery drill script for multisig operators"
labels: [security, tooling, docs, intermediate]
epic: E33
wave: 9
depends_on: [0978]
---

## Summary

During an active mainnet exploit or oracle anomaly, operators must pause both KeeperRegistry and Treasury rapidly without syntax errors or forgetting post-unpause checks. Implement scripts/emergency-pause.sh supporting --pause and --unpause across both contracts via unsigned multisig XDR or authorized pause key, verifying paused state on-chain and documenting drill steps in docs/runbooks/contract-paused.md.

## Acceptance criteria

- [ ] emergency-pause.sh builds or submits pause/unpause calls for registry and treasury contracts and confirms is_paused() state transitions.
- [ ] Script verifies withdrawal liveness (invariant I-6) remains functional while paused via read-only simulation.
- [ ] docs/runbooks/contract-paused.md incorporates emergency-pause.sh into its operator response checklist.

## Files

- `scripts/emergency-pause.sh`
- `docs/runbooks/contract-paused.md`
- `docs/ADMIN_OPERATIONS.md`
