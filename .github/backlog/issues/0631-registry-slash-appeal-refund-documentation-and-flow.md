---
title: "fix(keeper-registry): support authorized refund_payer in resolve_slash_appeal"
labels: [contract, staking, enhancement, advanced]
epic: E23
wave: 6
depends_on: [0608, 0613]
---

## Summary

KeeperRegistry::resolve_slash_appeal in contracts/keeper-registry/src/staking.rs hardcodes pulling the refund from admin, which fails when admin is a GovernanceContract that holds no reward tokens even though slashed funds were routed to a Treasury or dedicated appeal reserve. Allow an optional refund_source: Address (defaulting to admin) that authorizes the refund transfer while admin authorizes the resolution.

## Acceptance criteria

- [ ] resolve_slash_appeal accepts or resolves an authorized refund source (or dedicated reserve) that calls require_auth() when uphold_appeal is true.
- [ ] Upheld appeals remain CEI-safe (Slash record removed before token transfer) and fail cleanly if refund source lacks balance.
- [ ] docs/STAKING_DESIGN.md and contracts/keeper-registry/src/test/staking.rs document and test multisig/governance appeal refund funding.

## Files

- `contracts/keeper-registry/src/staking.rs`
- `contracts/keeper-registry/src/test/staking.rs`
- `docs/STAKING_DESIGN.md`
