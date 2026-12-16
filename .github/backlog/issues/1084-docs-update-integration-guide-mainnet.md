---
title: "docs(mainnet): update docs/INTEGRATION_GUIDE.md with mainnet fees and conditions"
labels: [docs, oracle, ts-sdk, intermediate]
epic: E37
wave: 10
depends_on: [1055, 1080]
---

## Summary

Protocol teams rely on docs/INTEGRATION_GUIDE.md to choose verifiers, attach Reflector price conditions, and size rewards accurately. Refresh the guide with finalized mainnet fee_bps and min_reward values, mainnet Reflector oracle addresses, and production verifier trust-boundary recommendations.

## Acceptance criteria

- [ ] Worked reward-sizing calculation in docs/INTEGRATION_GUIDE.md uses finalized mainnet fee_bps and min_reward parameters
- [ ] Oracle and condition integration snippets reference live mainnet Reflector and condition contract IDs
- [ ] Verifier guidance aligns with post-audit docs/VERIFIER_DESIGN.md and docs/AUDIT_SCOPE.md

## Files

- `docs/INTEGRATION_GUIDE.md`
- `docs/ECONOMICS.md`
- `docs/VERIFIER_DESIGN.md`
