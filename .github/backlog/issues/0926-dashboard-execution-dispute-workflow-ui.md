---
title: "feat(dashboard): add Execution Dispute workflow UI on TaskDetailPage and KeeperPage"
labels: [dashboard, staking, enhancement, intermediate]
epic: E31
wave: 8
depends_on: [0914]
---

## Summary

KeeperRegistry supports dispute_execution during the post-execution dispute_window, but neither TaskDetailPage nor OwnerActions exposes a way to flag a suspicious execution or inspect dispute state. Add dispute window countdown metadata to executed tasks on TaskDetailPage and wire RegistryOperations.disputeExecution for authorized callers. Highlight disputed credits on both TaskDetailPage and KeeperPage.

## Acceptance criteria

- [ ] TaskDetailPage shows dispute window status for executed tasks and provides a Raise Execution Dispute action when eligible.
- [ ] WalletProvider wires disputeExecution to KeeperRegistryClient.disputeExecution and handles NoPendingCredit/DisputeWindowClosed errors cleanly.
- [ ] Tests cover dispute button visibility based on caller role, task status, and remaining dispute window ledgers.

## Files

- `apps/dashboard/src/pages/TaskDetail.tsx`
- `apps/dashboard/src/components/OwnerActions.tsx`
- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/data/types.ts`
