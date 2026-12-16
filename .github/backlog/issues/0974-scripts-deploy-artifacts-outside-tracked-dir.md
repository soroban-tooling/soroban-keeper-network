---
title: "fix(scripts): write deployment logs and manifests outside tracked scripts directory"
labels: [tooling, bug, good-first-issue]
epic: E33
wave: 9
depends_on: [0970]
---

## Summary

Both scripts/deploy.sh and scripts/testnet-governance-lifecycle.sh write timestamped .log files and *_deployed.json outputs directly inside the tracked scripts/ folder, cluttering git status and risking accidental commits of ephemeral logs. Route raw logs to a gitignored .deploy-artifacts/ (or DEPLOY_OUT_DIR) directory and write clean, deterministic deployment manifests under deployments/<network>/.

## Acceptance criteria

- [ ] Running deploy.sh or testnet-governance-lifecycle.sh leaves git status clean in scripts/.
- [ ] .gitignore excludes ephemeral deploy logs while deployments/<network>/ stores structured, reviewable JSON manifests.
- [ ] Both scripts support --out-dir to override artifact destination paths.

## Files

- `scripts/deploy.sh`
- `scripts/testnet-governance-lifecycle.sh`
- `.gitignore`
- `docs/DEPLOYMENTS.md`
