---
title: "perf(registry): update resource-baseline.json with measured reference verifier budgets"
labels: [contract, performance, tooling, good-first-issue]
epic: E25
wave: 6
depends_on: [0718]
---

## Summary

Update contracts/keeper-registry/resource-baseline.json and scripts/report-resource-cost.sh with the newly measured reference verifier entry points from resource_report. This enables the advisory resource-cost CI job to detect verifier cost regressions across pull requests.

## Acceptance criteria

- [ ] Update contracts/keeper-registry/resource-baseline.json with cpu_instructions and memory_bytes for all four reference verifier execution rows
- [ ] Verify scripts/report-resource-cost.sh compares every new entry point against baseline without missing-key warnings

## Files

- `contracts/keeper-registry/resource-baseline.json`
- `scripts/report-resource-cost.sh`
