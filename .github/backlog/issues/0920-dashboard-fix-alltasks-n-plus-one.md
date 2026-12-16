---
title: "perf(dashboard): eliminate N+1 task fetches in DashboardIndexer.allTasks"
labels: [dashboard, indexer, performance, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

apps/dashboard/src/data/indexer.ts implements allTasks by fetching task_registered events and then firing N separate GET /tasks/:id requests via Promise.all(ids.map((id) => this.task(id))). On mainnet with rate-limited indexer proxies, every explorer refresh bursts 26 HTTP requests and wastes bandwidth on event history payloads it discards. Replace this with a paginated list-tasks query or batch task lookup endpoint.

## Acceptance criteria

- [ ] DashboardIndexer.allTasks fetches task summaries in a single paginated HTTP request rather than N per-task GET /tasks/:id calls.
- [ ] TasksPage pagination, filtering, and sorting preserve identical behavior with reduced network request count.
- [ ] Unit tests verify allTasks issues one request per page and respects after/limit cursor parameters.

## Files

- `apps/dashboard/src/data/indexer.ts`
- `apps/dashboard/src/pages/Tasks.tsx`
- `apps/dashboard/src/pages/Tasks.test.tsx`
- `packages/indexer-client/src/index.ts`
