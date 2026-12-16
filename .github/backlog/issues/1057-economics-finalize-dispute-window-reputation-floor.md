---
title: "docs(economics): finalize mainnet dispute_window and reputation_floor launch settings"
labels: [staking, security, docs, intermediate]
epic: E36
wave: 10
depends_on: [1056]
---

## Summary

docs/AUDIT_SCOPE.md notes that reputation_floor should remain disabled (0) until self-dealing mitigations ship, while dispute_window trades keeper payout velocity against owner recourse. Finalize and document both launch parameter decisions in docs/ECONOMICS.md and docs/REPUTATION_SECURITY_REVIEW.md.

## Acceptance criteria

- [ ] docs/ECONOMICS.md locks in mainnet dispute_window ledgers (within MAX_EXECUTION_DISPUTE_WINDOW_LEDGERS) and documents liquidity impact on keepers
- [ ] reputation_floor is explicitly set to 0 at mainnet launch with clear governance criteria for future activation
- [ ] Both settings match the mainnet deployment initialization script and admin operations matrix

## Files

- `docs/ECONOMICS.md`
- `docs/REPUTATION_SECURITY_REVIEW.md`
- `contracts/keeper-registry/src/constants.rs`
