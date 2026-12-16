---
title: "ops(drill): execute and document malicious verifier and condition DoS drill"
labels: [security, keeper-bot, contract, advanced]
epic: E35
wave: 10
depends_on: [1037]
---

## Summary

Malicious task owners can attach panicking, CPU-heavy, or keeper-blacklisting verifiers and conditions to grief bots. Deploy an adversarial verifier and condition contract on testnet, verify keeper-bot-v2 pre-claim simulation and condition-fallback quarantine isolate them, and document the drill.

## Acceptance criteria

- [ ] incidents/drills/malicious-verifier-dos.md documents adversarial task behavior and bot quarantine response
- [ ] keeper-bot-v2 skips poisoned tasks without wasting transaction fees or starving healthy tasks
- [ ] Contract escrow and other owners' tasks remain completely unaffected throughout the drill

## Files

- `incidents/drills/malicious-verifier-dos.md`
- `examples/keeper-bot-v2/src/condition-fallback.ts`
- `docs/KEEPER_BOT_CONDITION_REQUIREMENTS.md`
