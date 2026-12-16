---
title: "feat(cli): implement skn events watch command for live contract event streaming"
labels: [cli, observability, enhancement, intermediate]
epic: E30
wave: 8
depends_on: [0834, 0835, 0836]
---

## Summary

skn events is listed in packages/cli/src/help.ts as unimplemented. Implement packages/cli/src/commands/events.ts with skn events watch polling Soroban RPC getEvents (and optionally indexer WebSocket when --indexer-url is set), decoding all registry/treasury/governance events into human lines or NDJSON.

## Acceptance criteria

- [ ] skn events watch supports --from-ledger <n>, --type <filter>, --contract <registry|treasury|governance>, --once, and --json (streaming one JSON object per line).
- [ ] Maintains pagination cursor across polls without duplicate event output and exits cleanly on SIGINT/SIGTERM.
- [ ] Unit tests verify event decoding, filtering, and --once cursor output.

## Files

- `packages/cli/src/commands/events.ts`
- `packages/cli/src/cli.ts`
- `packages/cli/src/help.ts`
