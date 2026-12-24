---
title: "docs(cli): regenerate docs/CLI.md and document mainnet multisig and hardware custody workflows"
labels: [cli, docs, security, good-first-issue]
epic: E30
wave: 8
depends_on: [0891, 0894, 0897, 0900, 0901, 0902, 0903]
---

## Summary

After adding governance, treasury, v7 admin, event streaming, and hardware/multisig signing commands to skn, packages/cli/README.md and generated CLI docs must be updated and verified against help.test.ts. Regenerate CLI docs and write a step-by-step mainnet operator custody runbook.

## Acceptance criteria

- [ ] node packages/cli/scripts/generate-cli-docs.mjs runs cleanly and updates docs/CLI.md with every new command and flag.
- [ ] packages/cli/README.md documents mainnet deployment, governance admin migration, treasury configuration, and --unsigned-xdr / hardware wallet signing workflows.
- [ ] packages/cli/test/help.test.ts passes verifying every command in COMMAND_HELP answers --help accurately.

## Files

- `packages/cli/scripts/generate-cli-docs.mjs`
- `packages/cli/README.md`
- `packages/cli/src/help.ts`
- `packages/cli/test/help.test.ts`
