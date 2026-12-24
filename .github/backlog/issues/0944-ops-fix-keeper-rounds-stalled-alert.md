---
title: "fix(ops): add soroban_keeper_last_round_timestamp_seconds gauge and fix KeeperRoundsStalled alert"
labels: [observability, keeper-bot, bug, intermediate]
epic: E32
wave: 9
depends_on: []
---

## Summary

ops/prometheus/alerts.yml defines KeeperRoundsStalled as time() - timestamp(soroban_keeper_round_duration_seconds) > 300, which fails because Prometheus timestamp() returns the scrape time while the exporter keeps emitting the last cached gauge value even after the keeper loop hangs. Export a new soroban_keeper_last_round_timestamp_seconds gauge updated only upon round completion in keeper-bot-v2 and register it in ops/src/metrics.mjs. Update KeeperRoundsStalled to alert on time() - soroban_keeper_last_round_timestamp_seconds > 300.

## Acceptance criteria

- [ ] examples/keeper-bot-v2 exports soroban_keeper_last_round_timestamp_seconds set to Unix seconds whenever a polling round completes.
- [ ] ops/src/metrics.mjs METRIC_CATALOG includes soroban_keeper_last_round_timestamp_seconds and ops/prometheus/alerts.yml uses it in KeeperRoundsStalled.
- [ ] npm run check:metrics --prefix ops and promtool check rules pass.

## Files

- `ops/prometheus/alerts.yml`
- `ops/src/metrics.mjs`
- `examples/keeper-bot-v2/src/metrics.ts`
- `docs/OBSERVABILITY.md`
