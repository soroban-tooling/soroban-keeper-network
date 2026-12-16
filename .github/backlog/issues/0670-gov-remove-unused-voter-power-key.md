---
title: "refactor(governance): remove unused DataKey::VoterPower storage variant"
labels: [contract, correctness, good-first-issue]
epic: E24
wave: 6
depends_on: [0668]
---

## Summary

DataKey::VoterPower(u64, Address) in contracts/governance/src/lib.rs is dead schema left over from an earlier design before VoteRecord stored weight directly. Remove it from DataKey so storage layout reflects only active keys.

## Acceptance criteria

- [ ] DataKey::VoterPower is removed from governance storage keys.
- [ ] All existing governance tests and storage layout docs reflect the cleaned DataKey enum.
- [ ] No references to VoterPower remain in contracts/governance/.

## Files

- `contracts/governance/src/types.rs`
- `contracts/governance/src/lib.rs`
- `docs/STORAGE_LAYOUT.md`
