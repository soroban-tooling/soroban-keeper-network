---
title: "test(testnet): rehearse conditioned tasks against live testnet Reflector oracle"
labels: [contract, oracle, keeper-bot, intermediate]
epic: E35
wave: 10
depends_on: [1027]
---

## Summary

Verify that OracleDeviationCondition, PriceThresholdCondition, and TimeWindowCondition integrate cleanly with KeeperRegistry v7 and keeper-bot-v2 on live Stellar Testnet. Register tasks referencing each condition against live Reflector testnet feeds and confirm keeper-bot-v2 waits until is_met/check passes before claiming.

## Acceptance criteria

- [ ] Premature claim_task attempts emit ConditionNotMet while keeper-bot-v2 pre-claim simulation skips unmet tasks cleanly
- [ ] Once Reflector price or ledger time satisfies the condition, keeper-bot-v2 claims and executes the task end-to-end
- [ ] Testnet tx hashes for all three condition types are archived in the rehearsal log

## Files

- `contracts/conditions/oracle-deviation/src/lib.rs`
- `contracts/conditions/price-threshold/src/lib.rs`
- `examples/keeper-bot-v2/src/conditions.ts`
- `docs/ORACLE_GUIDE.md`
