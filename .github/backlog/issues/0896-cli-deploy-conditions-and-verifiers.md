---
title: "feat(cli): add condition and verifier contract targets to skn deploy"
labels: [cli, oracle, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0895]
---

## Summary

Operators deploying condition contracts (time-window, price-threshold, oracle-deviation) and verifier contracts (task-bound) currently have to invoke stellar CLI manually. Add condition and verifier targets to skn deploy with initialization parameter validation.

## Acceptance criteria

- [ ] skn deploy condition --kind <time-window|price-threshold|oracle-deviation> --wasm <path> deploys and initializes the selected condition contract.
- [ ] skn deploy verifier --wasm <path> --registry <C...> deploys and configures the task-bound verifier contract.
- [ ] Tests in packages/cli/test/deploy.test.ts validate flag parsing, local validation, and deployment output.

## Files

- `packages/cli/src/commands/deploy.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/deploy.test.ts`
