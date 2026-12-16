---
title: "fix(dashboard): decode register_task transaction return value instead of racy taskCount minus one"
labels: [dashboard, bug, correctness, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

In apps/dashboard/src/wallet/WalletProvider.tsx, registerTask estimates the newly created task ID using Math.max(0, (await client.taskCount()) - 1) after submitSignedTransaction resolves. Under concurrent mainnet registrations, another user task submitted in the same or adjacent ledger shifts taskCount, displaying the wrong task link to the owner. Decode the actual u64 task ID directly from the submitted transaction return Meta ScVal.

## Acceptance criteria

- [ ] registerTask returns the exact u64 task ID decoded from submitSignedTransaction result meta instead of querying client.taskCount().
- [ ] If transaction result decoding fails or returns unexpected ScVal types, an explicit error is surfaced rather than guessing taskCount minus one.
- [ ] Unit tests verify concurrent taskCount changes do not alter the returned task ID.

## Files

- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `packages/sdk-ts/src/transactionBuilder.ts`
- `apps/dashboard/src/pages/RegisterTask.tsx`
