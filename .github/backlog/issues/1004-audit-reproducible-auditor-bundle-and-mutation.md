---
title: "build(audit): package reproducible auditor build, pinned toolchain, fuzz corpus, and mutation script"
labels: [security, testing, tooling, advanced]
epic: E34
wave: 9
depends_on: [1000, 1001, 1002]
---

## Summary

Auditors reviewing the post-fix commit need a deterministic verification script that installs pinned toolchains, runs workspace and contract tests, replays the archived fuzz corpus, executes mutation testing on critical paths, and records exact hashes. Create scripts/audit-verify.sh alongside updated instructions in docs/AUDIT_PACKAGE.md and docs/FUZZING.md so an independent reviewer can reproduce all evidence in one command.

## Acceptance criteria

- [ ] scripts/audit-verify.sh verifies rust-toolchain.toml and .tool-versions pins, runs fmt/clippy/test/audit/deny, builds deterministic WASMs, and runs smoke fuzzing plus mutation testing checks.
- [ ] Fuzz corpus snapshots and scripts/run-fuzz-targets.sh / generate-fuzz-coverage.sh execute cleanly from a fresh detached checkout.
- [ ] docs/AUDIT_PACKAGE.md and docs/FUZZING.md document exact invocation commands and expected evidence artifacts.

## Files

- `scripts/audit-verify.sh`
- `scripts/run-fuzz-targets.sh`
- `scripts/generate-fuzz-coverage.sh`
- `docs/AUDIT_PACKAGE.md`
- `docs/FUZZING.md`
