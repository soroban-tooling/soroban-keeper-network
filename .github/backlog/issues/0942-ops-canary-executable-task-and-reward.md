---
title: "fix(ops): configure canary with executable target task type and profitable reward"
labels: [observability, keeper-bot, bug, intermediate]
epic: E32
wave: 9
depends_on: [0940]
---

## Summary

ops/src/canary.mjs defaults to TaskType.Custom, raw UTF-8 string bytes canary:N as calldata, and reward = 1n, which no real keeper-bot-v2 instance can execute profitably or decode as a valid contract invocation. Configure canary registration with a real target contract/function calldata payload, configurable TaskType, and a reward above protocol min_reward and keeper profitability thresholds. Validate calldata JSON/XDR encoding at startup.

## Acceptance criteria

- [ ] createCanary accepts configurable targetContract, targetFunction, targetArgs, taskType, and ttlLedgers/lockLedgers to produce valid executable calldata.
- [ ] ops/canary/index.mjs validates CANARY_REWARD against on-chain min_reward() at startup and logs a clear error if unprofitable.
- [ ] Canary tests assert valid encoded calldata payloads and end-to-end execution tracking against a mock keeper.

## Files

- `ops/src/canary.mjs`
- `ops/canary/index.mjs`
- `ops/test/canary.test.mjs`
