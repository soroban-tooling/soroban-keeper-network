---
title: "test(fuzz): update governance fuzz target and add governance_token fuzz target"
labels: [contract, testing, security, advanced]
epic: E24
wave: 6
depends_on: [0645, 0653, 0666]
---

## Summary

fuzz/fuzz_targets/governance.rs tests unchecked quorum arithmetic in isolation and no fuzz target exists for GovernanceToken checkpoints, vesting, or self-transfer invariants. Update governance.rs to match checked quorum math and add fuzz/fuzz_targets/governance_token.rs.

## Acceptance criteria

- [ ] fuzz/fuzz_targets/governance.rs exercises checked quorum_threshold, snapshot_ledger = created_at.saturating_sub(1), and vote tally invariants.
- [ ] fuzz/fuzz_targets/governance_token.rs is added to fuzz/Cargo.toml and drives arbitrary transfer, burn, vesting, and balance_at binary-search sequences.
- [ ] Both fuzz targets compile and pass smoke iterations via scripts/run-fuzz-targets.sh.

## Files

- `fuzz/fuzz_targets/governance.rs`
- `fuzz/fuzz_targets/governance_token.rs`
- `fuzz/Cargo.toml`
