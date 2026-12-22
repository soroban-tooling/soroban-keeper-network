---
title: "test(ops): add automated promtool unit tests verifying every Prometheus alert fires and resolves"
labels: [observability, testing, intermediate]
epic: E32
wave: 9
depends_on: [0944]
---

## Summary

CI currently runs promtool check rules on ops/prometheus/alerts.yml, which validates syntax only and never proves that alert PromQL expressions fire on synthetic failure series or resolve on recovery. Add ops/prometheus/alerts.test.yml covering every alert group using promtool test rules with time-series test cases. Wire the test suite into CI alongside check-metrics.mjs.

## Acceptance criteria

- [ ] ops/prometheus/alerts.test.yml tests firing and non-firing/recovery cases for every alert rule in ops/prometheus/alerts.yml.
- [ ] promtool test rules ops/prometheus/alerts.test.yml passes locally and in .github/workflows/ci.yml.
- [ ] Threshold boundary cases (e.g., lag == 10 vs lag == 11) are explicitly verified.

## Files

- `ops/prometheus/alerts.test.yml`
- `ops/prometheus/alerts.yml`
- `.github/workflows/ci.yml`
