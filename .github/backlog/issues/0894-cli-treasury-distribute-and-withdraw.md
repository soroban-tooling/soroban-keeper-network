---
title: "feat(cli): add skn treasury distribute and withdraw subcommands"
labels: [cli, enhancement, good-first-issue]
epic: E30
wave: 8
depends_on: [0892]
---

## Summary

Add skn treasury distribute and skn treasury withdraw subcommands to distribute funds across configured treasury recipients and allow individual recipients to claim their accrued balances.

## Acceptance criteria

- [ ] skn treasury distribute --amount <stroops> validates positive amount, displays registered recipients, and invokes TreasuryClient.distribute.
- [ ] skn treasury withdraw reads recipientBalance first and returns cleanly without submitting when balance is 0n, or withdraws and prints the transferred amount.
- [ ] Tests in packages/cli/test/treasury.test.ts cover distribution, zero-balance withdraw skip, and non-zero withdraw.

## Files

- `packages/cli/src/commands/treasury/index.ts`
- `packages/cli/src/help.ts`
- `packages/cli/test/treasury.test.ts`
