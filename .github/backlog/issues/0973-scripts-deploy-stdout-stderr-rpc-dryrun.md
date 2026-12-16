---
title: "fix(scripts): separate stdout/stderr, add RPC_URL override, --dry-run, and mainnet confirmation in deploy.sh"
labels: [tooling, bug, correctness, intermediate]
epic: E33
wave: 9
depends_on: [0970]
---

## Summary

scripts/deploy.sh mixes stdout and stderr with 2>&1 | tee | tail -1 when capturing WASM_HASH and CONTRACT_ID, hardcodes RPC_URL per network without honoring an RPC_URL override, lacks a --dry-run simulation flag, and deploys to mainnet without interactive confirmation. Separate diagnostic logs to stderr so machine outputs stay clean, honor RPC_URL, add --dry-run, and require explicit typed confirmation on mainnet.

## Acceptance criteria

- [ ] WASM_HASH and CONTRACT_ID extraction reads stdout cleanly without capturing error banners, failing immediately on non-zero stellar CLI exits.
- [ ] RPC_URL environment variable or --rpc-url flag overrides default network RPC URLs.
- [ ] --dry-run validates prerequisites, builds/verifies WASMs, and simulates transactions without submitting; mainnet runs require explicit interactive confirmation.

## Files

- `scripts/deploy.sh`
- `docs/DEPLOYING.md`
