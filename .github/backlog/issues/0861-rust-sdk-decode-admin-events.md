---
title: "feat(rust-sdk): decode remaining registry admin events in events.rs"
labels: [rust-sdk, enhancement, good-first-issue]
epic: E29
wave: 8
depends_on: [0860]
---

## Summary

rust-sdk/src/events.rs only decodes Paused, FeesSwept, and Initialized among admin events, omitting FeeUpdated, AdminTransferred, MinRewardUpdated, Upgraded, MinStakeUpdated, DisputeWindowUpdated, and ReputationFloorUpdated. Add typed decoders for all remaining admin events from contracts/keeper-registry/src/events.rs.

## Acceptance criteria

- [ ] decode_event decodes fee:admin, admin:xfer, minrwd:admin, upgrade:admin, minstk:admin, disptwin:admin, and repfloor:admin.
- [ ] UpgradedEvent carries admin: Address and new_wasm_hash: BytesN<32> matching emit_upgraded.
- [ ] Unit tests verify every admin event variant decodes cleanly from contract event XDR.

## Files

- `rust-sdk/src/events.rs`
- `rust-sdk/src/lib.rs`
- `rust-sdk/tests/client_tests.rs`
