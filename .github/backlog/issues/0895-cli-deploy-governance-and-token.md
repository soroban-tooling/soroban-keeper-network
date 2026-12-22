---
title: "feat(cli): add governance and governance-token targets to skn deploy"
labels: [cli, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0889]
---

## Summary

skn deploy in packages/cli/src/commands/deploy.ts only supports registry, treasury, and all targets. Extend skn deploy to support governance-token and governance targets (and include them when requested), persisting deployed governanceContractId and kprsTokenContractId into the active profile.

## Acceptance criteria

- [ ] skn deploy governance-token deploys and initializes KPRS token with --token-wasm, --admin, and --initial-supply.
- [ ] skn deploy governance deploys and initializes GovernanceContract with --governance-wasm, --admin, --kprs-token, and --registry.
- [ ] Deployed contract IDs are saved to skn.config.json under the selected profile and verified in packages/cli/test/deploy.test.ts.

## Files

- `packages/cli/src/commands/deploy.ts`
- `packages/cli/src/config.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/deploy.test.ts`
