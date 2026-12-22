---
title: "fix(ops): guard initial canary round in start() with runningRound overlap mutex"
labels: [observability, bug, correctness, good-first-issue]
epic: E32
wave: 9
depends_on: []
---

## Summary

In ops/src/canary.mjs, start() sets up setInterval guarded by if (runningRound) return, yet returns round() directly on line 110 without assigning runningRound. If the startup round takes longer than intervalMs, the first interval tick executes a second concurrent canary round, double-spending funds and skewing execution metrics. Wrap the initial round() call with the same runningRound promise assignment and finally cleanup.

## Acceptance criteria

- [ ] start() assigns runningRound before returning the initial round() promise and clears it in .finally().
- [ ] stop() prevents any new scheduled rounds and marks the canary inactive immediately.
- [ ] Fake-timer unit tests in ops/test/canary.test.mjs verify overlapping interval ticks are skipped while the initial round is still pending.

## Files

- `ops/src/canary.mjs`
- `ops/test/canary.test.mjs`
