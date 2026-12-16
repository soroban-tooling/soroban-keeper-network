---
title: "docs(rust-sdk): update README and crate-level docs for HTTP transport and v7 APIs"
labels: [rust-sdk, docs, good-first-issue]
epic: E29
wave: 8
depends_on: [0850, 0854, 0864]
---

## Summary

rust-sdk/README.md and src/lib.rs still describe the crate as transport-agnostic with no bundled HTTP client and show v6-era signatures. Update the README, crate-level examples, and VERSIONING.md to document HttpRpcTransport, HttpEventTransport, KeypairSigner, TreasuryRpcClient, GovernanceRpcClient, and v7 compatibility.

## Acceptance criteria

- [ ] rust-sdk/README.md provides copy-pasteable quickstart examples using HttpRpcTransport and KeypairSigner::from_secret.
- [ ] rust-sdk/src/lib.rs doctests compile and pass under cargo test --doc.
- [ ] cargo doc --no-deps builds with zero warnings across all public modules.

## Files

- `rust-sdk/README.md`
- `rust-sdk/src/lib.rs`
- `rust-sdk/VERSIONING.md`
