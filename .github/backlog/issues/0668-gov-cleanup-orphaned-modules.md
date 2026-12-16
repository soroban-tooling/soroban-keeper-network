---
title: "refactor(governance): remove orphaned dead files and split lib.rs cleanly"
labels: [contract, tooling, intermediate]
epic: E24
wave: 6
depends_on: []
---

## Summary

contracts/governance/src/ contains orphaned files constants.rs, types.rs, internal.rs, and errors.rs that are never declared as modules in lib.rs and define conflicting schemas (GovernanceDataKey, ProposalType, VoteChoice::Yes). Split the active implementation in lib.rs into clean modules matching keeper-registry and treasury and eliminate dead code.

## Acceptance criteria

- [ ] contracts/governance/src/lib.rs declares mod constants, errors, events, internal, types, and views, eliminating all orphaned duplicate definitions.
- [ ] All public ABI types (GovernanceError, GovernableAction, Proposal, ProposalStatus, VoteChoice, VoteRecord, DataKey) keep their exact field names and discriminants.
- [ ] cargo clippy --package keeper-governance --all-targets passes with zero dead-code warnings.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/constants.rs`
- `contracts/governance/src/types.rs`
- `contracts/governance/src/internal.rs`
- `contracts/governance/src/errors.rs`
