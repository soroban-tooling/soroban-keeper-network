---
title: "fix(dashboard): display formatted XLM amounts consistently on TreasuryPage and AdminPage"
labels: [dashboard, bug, good-first-issue]
epic: E31
wave: 8
depends_on: []
---

## Summary

KeeperPage and TaskDetailPage use formatStroops from apps/dashboard/src/format.ts to display human-readable XLM values, whereas TreasuryPage and AdminPage render raw integers like 10,000,000 stroops. Standardize reward, fee, stake, and distribution columns onto formatStroops with stroops tooltip/subtext for precision. Update existing unit tests accordingly.

## Acceptance criteria

- [ ] TreasuryPage and AdminPage use formatStroops for all token/XLM balance, fee, reward, and stake amounts while preserving exact stroop values in secondary details or tooltips.
- [ ] format.test.ts verifies formatting for 0n, sub-XLM stroop amounts, and large multi-million XLM values without floating-point precision loss.
- [ ] Admin.test.tsx and Treasury.test.tsx pass with updated formatted outputs.

## Files

- `apps/dashboard/src/pages/Treasury.tsx`
- `apps/dashboard/src/pages/Admin.tsx`
- `apps/dashboard/src/format.ts`
- `apps/dashboard/src/format.test.ts`
