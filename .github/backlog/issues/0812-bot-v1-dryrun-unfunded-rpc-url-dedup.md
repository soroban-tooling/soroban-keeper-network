---
title: "fix(keeper-bot): fix DRY_RUN without funded key, honor RPC_URL override, and remove duplicate dryRun config key"
labels: [keeper-bot, bug, correctness, intermediate]
epic: E27
wave: 7
depends_on: []
---

## Summary

examples/keeper-bot/index.js defines dryRun twice in the CONFIG literal, ignores process.env.RPC_URL in favor of NETWORK_PRESETS[network].rpcUrl, and fails during DRY_RUN without a funded key because readContract calls server.getAccount(keypair.publicKey()) on a freshly generated random keypair. Deduplicate dryRun, support RPC_URL env override, and use a zero-sequence dummy Account for read-only simulation when DRY_RUN=true without a funded account.

## Acceptance criteria

- [ ] CONFIG object in validateAndLoadConfig defines dryRun once and honors process.env.RPC_URL when set (validating http/https URL format).
- [ ] When DRY_RUN=true and no funded KEEPER_SECRET_KEY is supplied, readContract and estimateTaskProfitability simulate against a zero-sequence Account without calling server.getAccount on an unfunded random public key.
- [ ] Dry-run startup and evaluation tests pass offline without funded-account 404 errors.

## Files

- `examples/keeper-bot/index.js`
- `examples/keeper-bot/test/dryrun.test.js`
- `examples/keeper-bot/.env.example`
