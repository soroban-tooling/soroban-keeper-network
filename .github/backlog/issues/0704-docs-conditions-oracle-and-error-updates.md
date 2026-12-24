---
title: "chore(docs): update TASK_CONDITIONS_DESIGN.md, ORACLE_GUIDE.md, and ERRORS.md for E25"
labels: [docs, oracle, good-first-issue]
epic: E25
wave: 6
depends_on: [0694, 0698, 0699]
---

## Summary

Update condition and oracle documentation to reflect the unified ITaskCondition::is_met interface, per-task condition mappings, composite AND/OR conditions, Reflector fallback/staleness circuit breakers, and any new condition contract error variants in docs/ERRORS.md.

## Acceptance criteria

- [ ] docs/TASK_CONDITIONS_DESIGN.md and docs/ORACLE_GUIDE.md document per-task mappings, composite conditions, and Reflector normalization/staleness rules.
- [ ] docs/ERRORS.md documents all ConditionError and DeviationError variants across contracts/conditions/*/src/errors.rs (if split) or lib.rs.
- [ ] scripts/check-md-links.py and scripts/check-error-docs.sh exit 0.

## Files

- `docs/TASK_CONDITIONS_DESIGN.md`
- `docs/ORACLE_GUIDE.md`
- `docs/ERRORS.md`
