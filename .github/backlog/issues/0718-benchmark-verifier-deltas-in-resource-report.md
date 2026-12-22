---
title: "perf(registry): measure CPU and memory deltas per reference verifier in resource_report"
labels: [contract, performance, testing, intermediate]
epic: E25
wave: 6
depends_on: [0715]
---

## Summary

Extend contracts/keeper-registry/src/test/resource_report.rs to attach each reference verifier (signature, oracle, target-state, multisig) to a task and measure execute_task budget deltas. Currently resource_report only benchmarks no-verifier execute_task, leaving verifier fee estimates unmeasured.

## Acceptance criteria

- [ ] Add execute_task_with_signature_verifier, execute_task_with_oracle_verifier, execute_task_with_target_state_verifier, and execute_task_with_multisig_verifier rows to resource_report
- [ ] Output measured cpu_instructions and memory_bytes to target/resource-report.json via Env::cost_estimate().budget()
- [ ] Run cargo test -p keeper-registry resource_report -- --ignored --nocapture cleanly

## Files

- `contracts/keeper-registry/src/test/resource_report.rs`
