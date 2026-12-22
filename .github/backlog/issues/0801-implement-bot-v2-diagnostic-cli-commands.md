---
title: "feat(bot-v2): implement diagnostic CLI status, balances, and dry-run subcommands"
labels: [keeper-bot, cli, security, intermediate]
epic: E27
wave: 7
depends_on: [0796]
---

## Summary

Complete examples/keeper-bot-v2/src/cli.ts so operators can run read-only diagnostic commands (status, balances, history, dry-run) against the persistent TaskStateStore and RPC without starting the full daemon. Enforce secret redaction per docs/KEEPER_BOT_V2_SECURITY_REVIEW.md section 2.1.

## Acceptance criteria

- [ ] Implement status, balances, history, and --dry-run commands in src/cli.ts
- [ ] Pass all printed config/diagnostics through safeErrorMessage / secret redaction so KEEPER_SECRET_KEY and SIGNING_KEY_POOL never appear
- [ ] Verify test/cli.test.ts and src/key-hygiene.test.ts pass with strict redaction assertions

## Files

- `examples/keeper-bot-v2/src/cli.ts`
- `examples/keeper-bot-v2/test/cli.test.ts`
- `examples/keeper-bot-v2/src/key-hygiene.test.ts`
