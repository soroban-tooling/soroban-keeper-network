---
title: "docs(launch): create dApp integrator mainnet onboarding checklist"
labels: [docs, ts-sdk, rust-sdk, good-first-issue]
epic: E37
wave: 10
depends_on: [1084, 1096]
---

## Summary

Create docs/INTEGRATOR_ONBOARDING.md as an actionable launch checklist for DeFi and protocol teams deploying tasks onto Stellar Mainnet. Cover mainnet contract ID binding, reward gross-up math, Reflector condition selection, verifier security expectations, and indexer monitoring.

## Acceptance criteria

- [ ] docs/INTEGRATOR_ONBOARDING.md provides a concise step-by-step checklist from testnet validation to mainnet task registration
- [ ] Includes links to hardened examples in examples/README.md, docs/INTEGRATION_GUIDE.md, and docs/VERIFIERS.md
- [ ] Reviewed against mainnet parameters and passes scripts/check-md-links.py

## Files

- `docs/INTEGRATOR_ONBOARDING.md`
- `docs/INTEGRATION_GUIDE.md`
- `examples/README.md`
