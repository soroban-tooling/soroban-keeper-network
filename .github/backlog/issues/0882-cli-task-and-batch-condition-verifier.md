---
title: "feat(cli): support --condition in skn task register and condition/verifier columns in batch register"
labels: [cli, enhancement, good-first-issue]
epic: E30
wave: 8
depends_on: [0880]
---

## Summary

skn task register in packages/cli/src/commands/task/register.ts supports --verifier but has no --condition flag, and skn batch register does not parse condition or verifier fields from JSON or CSV task files. Add --condition validation to task register and optional condition/verifier columns to batch register.

## Acceptance criteria

- [ ] skn task register accepts --condition <C...> validating StrKey.isValidContract and forwards it to client.registerTask.
- [ ] skn batch register normalizeEntry parses optional condition and verifier fields from JSON objects and CSV headers, validating contract address format locally.
- [ ] Dry-run output and --json output display configured condition and verifier addresses, and tests in task.test.ts and batch-register.test.ts pass.

## Files

- `packages/cli/src/commands/task/register.ts`
- `packages/cli/src/commands/batch/register.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/task.test.ts`
- `packages/cli/test/batch-register.test.ts`
