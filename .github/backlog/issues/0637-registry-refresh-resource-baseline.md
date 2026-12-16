---
title: "chore(keeper-registry): refresh resource-baseline.json after E23 hardening"
labels: [contract, performance, observability, good-first-issue]
epic: E23
wave: 6
depends_on: [0610, 0615, 0620, 0629]
---

## Summary

Changes to extend_deadline, increase_reward, cancel_task, expire_task, withdraw_rewards, and batch_register_tasks alter CPU instructions and memory bytes measured by contracts/keeper-registry/src/test/resource_report.rs. Regenerate contracts/keeper-registry/resource-baseline.json so scripts/report-resource-cost.sh stays accurate in CI.

## Acceptance criteria

- [ ] Running the resource_report test regenerates target/resource-report.json covering all updated entry points including propose_admin, accept_admin, and renew_task_ttl.
- [ ] contracts/keeper-registry/resource-baseline.json is updated with the new baseline metrics.
- [ ] scripts/report-resource-cost.sh runs cleanly with 0% delta against the updated baseline.

## Files

- `contracts/keeper-registry/resource-baseline.json`
- `contracts/keeper-registry/src/test/resource_report.rs`
- `scripts/report-resource-cost.sh`
