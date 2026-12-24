---
title: "fix(dashboard): compute required_ttl_ledgers from task deadline instead of hardcoded 17280"
labels: [dashboard, bug, correctness, advanced]
epic: E31
wave: 8
depends_on: []
---

## Summary

In apps/dashboard/src/wallet/WalletProvider.tsx, registrationArgs hardcodes u32Arg(17_280, ttlLedgers), which sets task storage TTL to roughly one day regardless of the user-selected deadline. On mainnet, tasks with deadlines further than 24 hours out will expire from Soroban state before execution or cancellation. Compute required_ttl_ledgers dynamically from (deadline - now) / 5s plus a safety margin clamped to ledger archival bounds, and fetch the latest ledger sequence before building.

## Acceptance criteria

- [ ] registrationArgs derives ttlLedgers dynamically from the task deadline relative to current ledger time plus a documented safety buffer.
- [ ] RegisterTaskPage warns users or rejects deadlines whose computed TTL exceeds Soroban maximum persistent entry TTL limits.
- [ ] Unit tests in apps/dashboard/src/wallet/ verify multi-day deadlines produce proportional ttlLedgers values rather than 17280.

## Files

- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/pages/RegisterTask.tsx`
- `apps/dashboard/src/data/types.ts`
