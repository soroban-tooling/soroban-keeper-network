---
title: "feat(bot-v2): persist in-flight claim state, tx hashes, and cursor checkpoints in TaskStateStore"
labels: [keeper-bot, correctness, enhancement, intermediate]
epic: E27
wave: 7
depends_on: [0795]
---

## Summary

Extend TaskStateStore in examples/keeper-bot-v2/src/db/store.ts and schema.ts to persist claimed status, claiming keeper publicKey, claim_ledger, tx hashes, and the last scanned event ledger/cursor. Currently schema.ts only records final task outcomes and drops in-flight claim context across restarts.

## Acceptance criteria

- [ ] Add claim_tx_hash, exec_tx_hash, claim_ledger, and ingestion_checkpoints table in src/db/schema.ts
- [ ] Persist claim intent before broadcast and update outcomes atomically in TaskStateStore
- [ ] Add tests verifying checkpoint persistence and recovery of in-flight claimed tasks

## Files

- `examples/keeper-bot-v2/src/db/store.ts`
- `examples/keeper-bot-v2/src/db/schema.ts`
- `examples/keeper-bot-v2/test/db.test.ts`
