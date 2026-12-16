---
title: "feat(conditions): implement AndCondition and OrCondition composite condition contract"
labels: [contract, enhancement, security, advanced]
epic: E25
wave: 6
depends_on: [0694]
---

## Summary

Many automation tasks require combining conditions (e.g., time window open AND price above threshold, OR oracle deviation exceeded). Implement a composite condition contract at contracts/conditions/composite implementing ITaskCondition::is_met(task_id) with configurable All (AND) / Any (OR) combinator over a bounded list of child condition addresses.

## Acceptance criteria

- [ ] New crate contracts/conditions/composite (added to Cargo.toml members) supports per-task and global composite configs with CombineMode::And and CombineMode::Or.
- [ ] Child condition list is capped at MAX_CHILD_CONDITIONS (e.g., 4), rejects empty lists or self-referential contract addresses, and uses try_is_met for panic isolation.
- [ ] Tests verify short-circuiting AND/OR semantics, panicking-child isolation (returns false for that child), and TTL extensions.

## Files

- `Cargo.toml`
- `contracts/conditions/composite/Cargo.toml`
- `contracts/conditions/composite/src/lib.rs`
- `contracts/conditions/composite/src/test.rs`
