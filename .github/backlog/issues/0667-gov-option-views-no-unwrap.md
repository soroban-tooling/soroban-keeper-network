---
title: "fix(governance): return Option instead of panicking unwrap in config views"
labels: [contract, correctness, good-first-issue]
epic: E24
wave: 6
depends_on: [0657]
---

## Summary

admin(), kprs_token(), and registry() in contracts/governance/src/lib.rs call .unwrap(), panicking when queried before GovernanceContract::initialize. Align all governance address views with KeeperRegistry and Treasury's side-effect-free Option<Address> policy.

## Acceptance criteria

- [ ] admin, kprs_token, registry, and treasury views return Option<Address> without panicking on an uninitialized contract.
- [ ] total_token_supply returns 0 when uninitialized instead of defaulting to 100_000_000 * ONE_TOKEN.
- [ ] Tests verify all governance views succeed and return None/0 before initialize.

## Files

- `contracts/governance/src/lib.rs`
- `contracts/governance/src/test.rs`
