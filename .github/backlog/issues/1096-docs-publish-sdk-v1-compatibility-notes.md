---
title: "docs(sdk): update TS SDK and Rust SDK READMEs and VERSIONING guides for mainnet v1"
labels: [docs, ts-sdk, rust-sdk, good-first-issue]
epic: E37
wave: 10
depends_on: [1066, 1080]
---

## Summary

Ensure packages/sdk-ts/README.md, packages/sdk-ts/VERSIONING.md, rust-sdk/README.md, and rust-sdk/VERSIONING.md reflect mainnet contract IDs, v7 compatibility declarations, and v1.0.0 release guidance. Verify typedoc and cargo doc builds succeed without warnings.

## Acceptance criteria

- [ ] Both TS SDK and Rust SDK docs list supported contract versions through v7 and official mainnet network preset usage
- [ ] TypeDoc build in packages/sdk-ts and cargo doc in rust-sdk complete cleanly with zero broken doc links
- [ ] Migration notes explain upgrading from earlier pre-v7 SDK releases

## Files

- `packages/sdk-ts/README.md`
- `packages/sdk-ts/VERSIONING.md`
- `rust-sdk/README.md`
- `rust-sdk/VERSIONING.md`
