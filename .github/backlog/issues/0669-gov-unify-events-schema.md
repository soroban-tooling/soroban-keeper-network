---
title: "fix(governance): route all governance events through events.rs two-symbol schema"
labels: [contract, observability, correctness, intermediate]
epic: E24
wave: 6
depends_on: [0668]
---

## Summary

contracts/governance/src/lib.rs publishes inline env.events().publish calls with inconsistent topics like proposal_created and vote_cast while completely bypassing contracts/governance/src/events.rs, which defines the two-symbol (verb, gov) convention used by the indexer and docs/GOVERNANCE_EVENTS.md.

## Acceptance criteria

- [ ] Every state-mutating governance entry point emits its event via contracts/governance/src/events.rs helpers (including initialized and upgraded events).
- [ ] No duplicate inline env.events().publish calls remain in lib.rs.
- [ ] docs/GOVERNANCE_EVENTS.md and indexer event decoders match the emitted topic pairs and payloads.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/events.rs`
- `docs/GOVERNANCE_EVENTS.md`
