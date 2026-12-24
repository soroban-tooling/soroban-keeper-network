---
title: "feat(dashboard): add condition evaluation status and rejection diagnostics to Tasks and TaskDetail"
labels: [dashboard, enhancement, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

TaskState in apps/dashboard/src/data/types.ts already captures condition and condition_rejection_count, yet neither TasksPage nor TaskDetailPage surfaces why a pending conditional task has not been claimed or executed. Display attached condition contract links, rejection counts, and live registry is_claimable probe results on TaskDetailPage. Add a conditional-only filter toggle to TasksPage.

## Acceptance criteria

- [ ] TaskDetailPage displays the attached condition contract Address, condition_rejection_count, and live RPC isClaimable status.
- [ ] TasksPage includes a filter for tasks with an attached condition contract.
- [ ] TaskDetail.test.tsx and Tasks.test.tsx cover tasks with and without condition contracts.

## Files

- `apps/dashboard/src/pages/TaskDetail.tsx`
- `apps/dashboard/src/pages/Tasks.tsx`
- `apps/dashboard/src/data/types.ts`
- `apps/dashboard/src/pages/TaskDetail.test.tsx`
