---
title: "feat(sdk): expose vetted verifier query helpers in Rust and TypeScript SDKs"
labels: [rust-sdk, ts-sdk, enhancement, good-first-issue]
epic: E25
wave: 6
depends_on: [0714]
---

## Summary

Add typed wrapper methods for is_vetted_verifier, add_vetted_verifier, and remove_vetted_verifier in both rust-sdk and packages/sdk-ts. This allows Keeper Bot v2 and the frontend dashboard to read the advisory vetted-verifier signal directly from KeeperRegistry.

## Acceptance criteria

- [ ] Add is_vetted_verifier and admin vetted-verifier methods to KeeperRegistryClient in rust-sdk and packages/sdk-ts
- [ ] Add unit tests covering the new SDK client bindings and verify both SDK builds pass

## Files

- `rust-sdk/src/lib.rs`
- `packages/sdk-ts/src/client.ts`
