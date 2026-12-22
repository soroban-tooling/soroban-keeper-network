---
title: "feat(cli): generate shell completions and manpages for skn subcommands"
labels: [cli, docs, enhancement, good-first-issue]
epic: E30
wave: 8
depends_on: []
---

## Summary

Operators running skn across bash, zsh, and fish have no tab completion or offline manpage documentation, and help text in packages/cli/src/help.ts is only accessible interactively. Add a skn completions subcommand emitting bash, zsh, and fish completion scripts directly from HELP_GROUPS and command specs. Extend packages/cli/scripts/generate-cli-docs.mjs to output roff manpages alongside markdown CLI docs.

## Acceptance criteria

- [ ] skn completions bash, zsh, and fish output syntactically valid completion scripts covering all top-level groups, subcommands, and global flags.
- [ ] packages/cli/scripts/generate-cli-docs.mjs generates up-to-date roff manpage files without duplicating command metadata outside help.ts.
- [ ] CLI tests verify completion output stays synchronized with COMMAND_GROUPS and ADMIN_COMMANDS.

## Files

- `packages/cli/src/help.ts`
- `packages/cli/src/cli.ts`
- `packages/cli/scripts/generate-cli-docs.mjs`
- `packages/cli/README.md`
