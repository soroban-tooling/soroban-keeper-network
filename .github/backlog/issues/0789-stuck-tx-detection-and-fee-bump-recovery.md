---
title: "feat(bot-v2): implement stuck transaction polling, timeout handling, and fee-bump resubmission"
labels: [keeper-bot, correctness, enhancement, advanced]
epic: E27
wave: 7
depends_on: [0786, 0787]
---

## Summary

Add bounded transaction confirmation polling and stuck-tx recovery in the Soroban transaction pool so transactions left PENDING or TRY_AGAIN_LATER during network congestion do not hang workers forever or wedge an account's sequence number.

## Acceptance criteria

- [ ] Poll getTransaction with bounded timeout and exponential backoff, surfacing FAILED/NOT_FOUND outcomes cleanly
- [ ] On timeout or TRY_AGAIN_LATER, optionally resubmit with bumped inclusion fee (within feeCeilingStroops) or resync account sequence before releasing the account slot
- [ ] Tests simulate TRY_AGAIN_LATER, tx_bad_seq, and confirmation timeout recovery

## Files

- `examples/keeper-bot-v2/src/tx_pool.ts`
- `examples/keeper-bot-v2/src/accounts.ts`
- `examples/keeper-bot-v2/src/metrics.ts`
