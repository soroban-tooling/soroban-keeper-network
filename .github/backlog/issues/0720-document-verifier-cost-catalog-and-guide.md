---
title: "docs(verifiers): update VERIFIERS.md with measured cost deltas and integration guide"
labels: [docs, contract, performance, good-first-issue]
epic: E25
wave: 6
depends_on: [0714, 0719]
---

## Summary

Replace the blocked placeholder table in docs/VERIFIERS.md with the measured CPU/memory deltas over the no-verifier baseline and document deployment, key rotation, and advisory vetted-verifier checks. Cross-reference keeper-bot-v2 profitability surcharge estimation for operators.

## Acceptance criteria

- [ ] Populate docs/VERIFIERS.md cost table with real measured deltas from resource-baseline.json for signature, oracle, target-state, and multisig verifiers
- [ ] Document proof wire encodings, replay protection, and is_vetted_verifier usage in docs/VERIFIERS.md and docs/VERIFIER_DESIGN.md
- [ ] Confirm markdown link check passes cleanly on updated documentation

## Files

- `docs/VERIFIERS.md`
- `docs/VERIFIER_DESIGN.md`
