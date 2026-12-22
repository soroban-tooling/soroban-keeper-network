---
title: "feat(examples): update nextjs-starter and batch-register for v7 SDK and mainnet"
labels: [ts-sdk, dashboard, enhancement, intermediate]
epic: E36
wave: 10
depends_on: [1051, 1055]
---

## Summary

examples/nextjs-starter and examples/batch-register/index.js provide starter dApp UI and CSV batch task registration templates. Update both to use v7 BatchTaskParams (verifier and condition fields), mainnet network presets, and verify scripts/check-example-tests.js across all examples.

## Acceptance criteria

- [ ] examples/nextjs-starter builds cleanly with v7 SDK hooks and mainnet/testnet network selector
- [ ] examples/batch-register supports optional verifier and condition columns in CSV recipes and passes index.test.js
- [ ] node scripts/check-example-tests.js passes across every example workspace

## Files

- `examples/nextjs-starter/src/app/`
- `examples/batch-register/index.js`
- `examples/batch-register/index.test.js`
- `scripts/check-example-tests.js`
